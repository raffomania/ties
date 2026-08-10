use activitypub_federation::fetch::webfinger::webfinger_resolve_actor;
use anyhow::Result;
use axum::http::StatusCode;

use crate::{
    db,
    federation::{self, webfinger},
    forms::{
        bookmarks::CreateBookmark,
        links::CreateLink,
        users::{Credentials, Login},
    },
    tests::util::test_app::TestApp,
};

#[test_log::test(tokio::test)]
async fn spin_up_two_instances() -> anyhow::Result<()> {
    let mut app_a = TestApp::new().await;
    app_a.create_user("testa", "testpassword").await;

    let mut app_b = TestApp::new().await;
    app_b.create_user("testb", "testpassword").await;

    let login_page = app_a.req().get("/login").await.test_page().await;

    let input = Login {
        credentials: Credentials {
            username: "testa".to_string(),
            password: "testpassword".to_string(),
        },
        previous_uri: None,
    };

    let login_response = login_page
        .expect_status(StatusCode::SEE_OTHER)
        .fill_form("form", &input)
        .await;

    let cookie = login_response.headers().get("Set-Cookie").unwrap();
    assert!(!cookie.is_empty());

    // Check that we can't access instance B with user A
    let login_page = app_b.req().get("/login").await.test_page().await;

    let login_response = login_page
        .expect_status(StatusCode::OK)
        .fill_form("form", &input)
        .await;

    let cookie = login_response.headers().get("Set-Cookie");
    assert!(cookie.is_none());

    Ok(())
}

#[test_log::test(tokio::test)]
async fn can_resolve_user() -> Result<()> {
    let app_a = TestApp::new().await;
    let user = app_a.create_user("testa", "testpassword").await;
    let a_ap_user = db::ap_users::read_by_webfinger(
        &mut app_a.pool.begin().await?,
        &webfinger::Resource::from_name_and_url(user.username, &app_a.base_url)?,
    )
    .await?;
    app_a.serve();

    let app_b = TestApp::new().await;
    let ap_cx_b = app_b.state.federation_config.to_request_data();

    // Check that instance B can resolve user on instance A
    let b_ap_user = a_ap_user.ap_id.dereference(&ap_cx_b).await?;

    assert_ne!(b_ap_user.id, a_ap_user.id);
    assert_eq!(b_ap_user.username, a_ap_user.username);
    assert_eq!(b_ap_user.inbox_url, a_ap_user.inbox_url);
    assert_eq!(b_ap_user.ap_id, a_ap_user.ap_id);

    Ok(())
}

#[test_log::test(tokio::test)]
async fn can_resolve_bookmark() -> Result<()> {
    let app_a = TestApp::new().await;
    let app_b = TestApp::new().await;

    let user = app_a.create_test_user().await;
    let bookmark = app_a
        .create_bookmark(&user, "https://rafa.ee", "test")
        .await;
    let public_list = app_a.create_list(&user, "public").await;
    let mut tx = app_a.tx().await;
    db::links::insert(
        &mut tx,
        user.id,
        user.ap_user_id,
        CreateLink {
            src: public_list.id,
            dest: bookmark.id,
        },
    )
    .await?;
    tx.commit().await?;

    app_a.serve();
    let ap_cx_b = app_b.state.federation_config.to_request_data();
    // Check that instance B can resolve user on instance A
    let app_b_bookmark = bookmark.ap_id.dereference(&ap_cx_b).await?;
    // Check that bookmark is now in the DB of app b
    let mut tx = app_b.pool.begin().await?;
    db::bookmarks::by_id(&mut tx, app_b_bookmark.id).await?;

    assert_ne!(app_b_bookmark.id, bookmark.id);
    assert_eq!(app_b_bookmark.ap_id, bookmark.ap_id);
    assert_eq!(app_b_bookmark.url, bookmark.url);
    assert_eq!(app_b_bookmark.title, bookmark.title);

    Ok(())
}

#[test_log::test(tokio::test)]
async fn private_bookmark_is_not_available_over_activitypub() -> Result<()> {
    let mut app = TestApp::new().await;
    let user = app.create_test_user().await;
    let bookmark = app
        .create_bookmark(&user, "https://rafa.ee", "private")
        .await;

    app.req()
        .expect_status(StatusCode::NOT_FOUND)
        .get(&format!("/ap/bookmark/{}", bookmark.id))
        .await;

    Ok(())
}

#[test_log::test(tokio::test)]
async fn invalid_bookmark_url_returns_error() -> Result<()> {
    let invalid_bookmark = CreateBookmark {
        url: "not-a-valid-url".to_string(),
    };
    let result: Result<db::bookmarks::InsertBookmark, _> = invalid_bookmark.try_into();
    let error: anyhow::Error = result.err().unwrap().into();
    insta::assert_snapshot!(format!("{error:#}"));

    Ok(())
}

#[test_log::test(tokio::test)]
async fn can_resolve_webfinger() -> Result<()> {
    let app = TestApp::new().await;
    let user = app.create_user("testa", "testpassword").await;
    let local_ap_user = db::ap_users::read_by_webfinger(
        &mut app.pool.begin().await?,
        &webfinger::Resource::from_name_and_url(user.username, &app.base_url)?,
    )
    .await?;
    app.serve();

    let actor: db::ApUser = webfinger_resolve_actor(
        &format!("testa@{}", app.state.federation_config.domain()),
        &app.state.federation_config.to_request_data(),
    )
    .await?;

    assert_eq!(local_ap_user.id, actor.id);

    Ok(())
}

#[test_log::test(tokio::test)]
async fn can_follow_undo_follow() -> Result<()> {
    // Set up two test instances
    let app_a = TestApp::new().await;
    let user_a = app_a.create_test_user().await;
    let mut tx_a = app_a.tx().await;
    let ap_user_a = db::ap_users::read_by_id(&mut tx_a, user_a.ap_user_id).await?;

    let app_b = TestApp::new().await;
    let user_b = app_b.create_test_user().await;
    let mut tx_b = app_b.tx().await;
    let ap_user_b = db::ap_users::read_by_id(&mut tx_b, user_b.ap_user_id).await?;
    drop(tx_b);

    app_a.serve();
    app_b.serve();
    let ap_cx_a = app_a.state.federation_config.to_request_data();

    // Create a Follow activity that we'll undo
    let follow = federation::Follow::new(&ap_user_a, &ap_user_b, &ap_cx_a)?;
    follow
        .clone()
        .send(&ap_user_a, &ap_user_b, &ap_cx_a)
        .await?;

    let mut tx_b = app_b.tx().await;
    let followers = db::ap_users::list_remote_followers(&mut tx_b, user_b.ap_user_id).await?;
    drop(tx_b);
    assert!(!followers.is_empty());

    // Create the UndoFollow activity
    federation::UndoFollow::send(&ap_user_a, follow, &ap_cx_a).await?;

    let mut tx_b = app_b.tx().await;
    let followers = db::ap_users::list_remote_followers(&mut tx_b, user_b.ap_user_id).await?;
    drop(tx_b);
    assert!(followers.is_empty());

    Ok(())
}
