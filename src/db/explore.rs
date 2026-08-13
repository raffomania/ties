use sqlx::prelude::FromRow;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{db::AppTx, response_error::ResponseResult};

#[derive(FromRow)]
pub struct Activity {
    pub bookmark_id: Uuid,
    pub created_at: OffsetDateTime,

    pub url: String,
    pub title: Option<String>,
    #[allow(dead_code)]
    pub ap_id: String,

    pub username: String,
}

pub async fn public_activity_in_list(
    tx: &mut AppTx,
    list_id: Uuid,
) -> ResponseResult<Vec<Activity>> {
    let news = sqlx::query_as!(
        Activity,
        r#"
        with followed_users as materialized (
            select distinct ap_users.id as ap_user_id, ap_users.username
            from ap_users
            join bookmarks on bookmarks.url_ap_user_id = ap_users.id
            join links on links.dest_bookmark_id = bookmarks.id
            join lists on lists.id = links.src_list_id
            where links.src_list_id = $1
                and bookmarks.ap_user_id = lists.ap_user_id
        )
        select
            public_bookmarks.id as "bookmark_id!",
            public_bookmarks.created_at as "created_at!",
            public_bookmarks.url as "url!",
            public_bookmarks.title as "title!",
            public_bookmarks.ap_id as "ap_id!",
            followed_users.username
        from public_bookmarks
        inner join followed_users on public_bookmarks.ap_user_id = followed_users.ap_user_id
        order by public_bookmarks.created_at desc
        limit 5
        "#,
        list_id
    )
    .fetch_all(&mut **tx)
    .await?;

    Ok(news)
}
