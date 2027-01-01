#![deny(unsafe_code)]
//! Runtime integration witnesses for the field encoder.

#[cfg(test)]
mod tests {
  use brina_family::user::{PartialUserRef, User, UserIndex, UserRef, UserSelector};
  use brina_proto::{
    error::EncodeError,
    sheer::{self, Context},
  };
  use compio::{
    buf::BufResult,
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
  };
  use std::{cell::Cell, rc::Rc, time::Duration};

  #[derive(Debug)]
  struct BorrowedError<'a>(&'a str);
  impl From<EncodeError> for BorrowedError<'_> {
    fn from(_: EncodeError) -> Self {
      Self("encode")
    }
  }

  struct LocalDatabase {
    error: String,
    drops: Rc<Cell<usize>>,
  }
  struct Gone(Rc<Cell<usize>>);
  impl Drop for Gone {
    fn drop(&mut self) {
      self.0.set(self.0.get() + 1);
    }
  }
  async fn local_load<'a, V>(
    database: &'a Rc<LocalDatabase>,
    value: V,
    ms: u64,
    fail: bool,
  ) -> Result<V, BorrowedError<'a>> {
    let local = database.clone();
    let _guard = Gone(local.drops.clone());
    compio::time::sleep(Duration::from_millis(ms)).await;
    let _held_across_await = local.drops.get();
    if fail {
      Err(BorrowedError(database.error.as_str()))
    } else {
      Ok(value)
    }
  }
  async fn local_pending<'a, V>(
    database: &'a Rc<LocalDatabase>,
    value: V,
  ) -> Result<V, BorrowedError<'a>> {
    let _guard = Gone(database.drops.clone());
    std::future::pending::<()>().await;
    Ok(value)
  }

  #[compio::test]
  async fn compio_tcp_owned_buffer_and_local_futures() {
    let drops = Rc::new(Cell::new(0));
    let database = Rc::new(LocalDatabase {
      error: "down".into(),
      drops: drops.clone(),
    });
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let server_db = database.clone();
    let server = compio::runtime::spawn(async move {
      let (mut stream, _) = listener.accept().await.map_err(|e| e.to_string())?;
      let context = Context::default();
      let encoder = User::encoder(Vec::new(), &context)
        .encode_id(300_u32)
        .map_err(|e| format!("{e:?}"))?
        .fetch_name(local_load(&server_db, Rc::<str>::from("Ada"), 2, false))
        .fetch_nick(local_load(
          &server_db,
          Some(Rc::<str>::from("bee")),
          1,
          false,
        ));
      let encoder = encoder.join().await.map_err(|e| e.0.to_owned())?;
      let bytes = encoder
        .encode_admin(true)
        .map_err(|e| format!("{e:?}"))?
        .finish()
        .map_err(|e| format!("{e:?}"))?;
      let BufResult(result, bytes) = stream.write_all(bytes).await;
      result.map_err(|e| e.to_string())?;
      assert_eq!(bytes, b"\x08\xac\x02\x12\x03Ada\x1a\x03bee\x20\x01");
      Ok::<(), String>(())
    });
    let mut client = TcpStream::connect(address).await.unwrap();
    let BufResult(result, bytes) = client.read_exact(vec![0_u8; 15]).await;
    result.unwrap();
    server.await.unwrap().unwrap();
    assert_eq!(bytes, b"\x08\xac\x02\x12\x03Ada\x1a\x03bee\x20\x01");
    let context = Context::default();
    let loan: UserRef<'_> = sheer::decode(&bytes, &context).unwrap();
    let selector = UserSelector::of(&[UserIndex::Name]);
    let part: PartialUserRef<'_> = sheer::partial_decode(&bytes, &selector, &context).unwrap();
    compio::time::sleep(Duration::from_millis(1)).await;
    assert_eq!(loan.name(), "Ada");
    assert_eq!(
      (part.id(), part.name(), part.nick(), part.admin()),
      (None, Some("Ada"), None, None)
    );
    assert_eq!(part.name().unwrap().as_ptr(), bytes[5..8].as_ptr());
    assert_eq!(drops.get(), 2);

    drops.set(0);
    let mut buffer = b"prefix".to_vec();
    let encoder = User::encoder(&mut buffer, &context)
      .encode_id(1_u32)
      .unwrap()
      .fetch_name(local_pending(&database, Rc::<str>::from("Ada")))
      .fetch_nick(local_load(&database, Some(Rc::<str>::from("bee")), 1, true))
      .encode_admin(true)
      .unwrap();
    let error = match encoder.join().await {
      Err(error) => error,
      Ok(_) => panic!("expected error"),
    };
    assert_eq!(error.0, "down");
    assert_eq!(drops.get(), 2);
    assert_eq!(&buffer, b"prefix");

    drops.set(0);
    let encoder = User::encoder(&mut buffer, &context)
      .encode_id(1_u32)
      .unwrap()
      .fetch_name(local_pending(&database, Rc::<str>::from("Ada")))
      .fetch_nick(local_pending(&database, Some(Rc::<str>::from("bee"))))
      .encode_admin(true)
      .unwrap();
    let timed = compio::time::timeout(
      Duration::from_millis(10),
      encoder.join::<BorrowedError<'_>>(),
    )
    .await;
    assert!(timed.is_err());
    assert_eq!(drops.get(), 2);
    drop(timed);
    assert_eq!(&buffer, b"prefix");
  }

  async fn borrowed_load<'a>(value: &'a str) -> Result<&'a str, BorrowedError<'a>> {
    tokio::task::yield_now().await;
    if value.is_empty() {
      Err(BorrowedError(value))
    } else {
      Ok(value)
    }
  }
  async fn borrowed_optional<'a>(value: &'a str) -> Result<Option<&'a str>, BorrowedError<'a>> {
    Ok(Some(borrowed_load(value).await?))
  }

  #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
  async fn tokio_spawn_owns_outer_and_borrows_inner() {
    let task = tokio::spawn(async move {
      let context = Context::default();
      let name = String::from("Ada");
      let nick = String::from("bee");
      let result = async {
        let encoder = User::encoder(Vec::new(), &context)
          .encode_id(300_u32)?
          .fetch_name(borrowed_load(&name))
          .fetch_nick(borrowed_optional(&nick))
          .join()
          .await?
          .encode_admin(true)?;
        Ok::<_, BorrowedError<'_>>(encoder.finish()?)
      }
      .await;
      result.map_err(|error| error.0.to_owned())
    });
    assert_eq!(
      task.await.unwrap().unwrap(),
      b"\x08\xac\x02\x12\x03Ada\x1a\x03bee\x20\x01"
    );
  }

  #[compio::test]
  async fn compio_selected_response_and_partial_loop() {
    use brina_family::user::PartialUserField;
    let drops = Rc::new(Cell::new(0));
    let database = Rc::new(LocalDatabase {
      error: "down".into(),
      drops: drops.clone(),
    });
    let context = Context::default();
    let wanted = UserSelector::of(&[UserIndex::Id, UserIndex::Name, UserIndex::Nick]);
    let selected = wanted
      .retain_name(local_load(&database, true, 1, false))
      .retain_nick(local_load(&database, false, 1, false))
      .retain_admin(local_load(&database, true, 1, false))
      .join()
      .await
      .unwrap();
    let bytes = User::partial_encoder(Vec::new(), &selected, &context)
      .fetch_id(local_load(&database, 7_u32, 1, false))
      .fetch_name(local_load(&database, Rc::<str>::from("Ada"), 1, false))
      .fetch_nick(local_load(
        &database,
        Some(Rc::<str>::from("bee")),
        1,
        false,
      ))
      .join()
      .await
      .unwrap()
      .finish()
      .unwrap();
    assert_eq!(bytes, b"\x08\x07\x12\x03Ada");
    let mut reader = User::partial_decoder(&bytes, &selected, &context);
    let (mut id, mut name) = (None, None);
    while let Some(field) = reader.next().unwrap() {
      match field {
        PartialUserField::Id(h) => id = Some(h.decode::<u32>().unwrap()),
        PartialUserField::Name(h) => {
          compio::time::sleep(Duration::from_millis(1)).await;
          name = Some(h.decode::<&str>().unwrap());
        }
        _ => panic!("unexpected selected field"),
      }
    }
    compio::time::sleep(Duration::from_millis(1)).await;
    assert_eq!((id, name), (Some(7), Some("Ada")));
    assert_eq!(name.unwrap().as_ptr(), bytes[4..].as_ptr());
    assert_eq!(drops.get(), 4);
  }

  async fn borrowed_condition<'a>(
    database: &'a str,
    answer: bool,
  ) -> Result<bool, BorrowedError<'a>> {
    tokio::task::yield_now().await;
    if database.is_empty() {
      Err(BorrowedError(database))
    } else {
      Ok(answer)
    }
  }

  #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
  async fn tokio_selected_response_and_partial_loop() {
    use brina_family::user::PartialUserField;
    let task = tokio::spawn(async move {
      let context = Context::default();
      let database = String::from("db");
      let name = String::from("Ada");
      let wanted = UserSelector::of(&[UserIndex::Id, UserIndex::Name, UserIndex::Nick]);
      let selected = wanted
        .retain_name(borrowed_condition(&database, true))
        .retain_nick(borrowed_condition(&database, false))
        .join()
        .await
        .unwrap();
      let bytes = User::partial_encoder(Vec::new(), &selected, &context)
        .encode_id(7_u32)
        .unwrap()
        .fetch_name(borrowed_load(&name))
        .fetch_nick(borrowed_optional(&name))
        .join()
        .await
        .unwrap()
        .finish()
        .unwrap();
      assert_eq!(bytes, b"\x08\x07\x12\x03Ada");
      let mut reader = User::partial_decoder(&bytes, &selected, &context);
      let (mut id, mut name) = (None, None);
      while let Some(field) = reader.next().unwrap() {
        match field {
          PartialUserField::Id(h) => id = Some(h.decode::<u32>().unwrap()),
          PartialUserField::Name(h) => {
            tokio::task::yield_now().await;
            name = Some(h.decode::<&str>().unwrap());
          }
          _ => panic!("unexpected selected field"),
        }
      }
      tokio::task::yield_now().await;
      assert_eq!((id, name), (Some(7), Some("Ada")));
      assert_eq!(name.unwrap().as_ptr(), bytes[4..].as_ptr());
    });
    task.await.unwrap();
  }
}
