use crate::{db, tests::util::test_app::TestApp};

#[test_log::test(tokio::test)]
async fn explore_only_shows_bookmarks_that_are_still_public() -> anyhow::Result<()> {
    let app = TestApp::new().await;
    let subscriber = app.create_user("subscriber", "longpassword").await;
    let profile_owner = app.create_user("profile_owner", "longpassword").await;
    let other = app.create_user("other", "longpassword").await;

    // The subscriber follows the profile owner by linking a bookmark of their
    // profile to a public list.
    let subscriptions = app.create_list(&subscriber, "following").await;
    let profile_url = format!(
        "{}/user/{}",
        app.base_url.as_str().trim_end_matches('/'),
        profile_owner.username
    );
    let profile_bookmark = app.create_bookmark(&subscriber, &profile_url, "").await;
    app.create_link(&subscriber, subscriptions.id, profile_bookmark.id)
        .await;

    // One of the profile owner's bookmarks is public because it's linked from
    // one of their own public lists.
    let own_list = app.create_list(&profile_owner, "bookmarks").await;
    let bookmark = app
        .create_bookmark(&profile_owner, "https://example.com/", "example")
        .await;
    app.create_link(&profile_owner, own_list.id, bookmark.id)
        .await;

    // A third user also links the bookmark into their own public list.
    let other_list = app.create_list(&other, "other").await;
    app.create_link(&other, other_list.id, bookmark.id).await;

    let mut tx = app.tx().await;
    let activity = db::explore::public_activity_in_list(&mut tx, subscriptions.id).await?;
    assert_eq!(activity.len(), 1);
    assert_eq!(activity[0].bookmark_id, bookmark.id);

    // Once its owner makes their list private, the bookmark must not show up
    // anymore, even though another user's public list still links to it.
    db::lists::set_private(&mut tx, own_list.id, true).await?;
    let activity = db::explore::public_activity_in_list(&mut tx, subscriptions.id).await?;
    assert!(activity.is_empty());

    Ok(())
}
