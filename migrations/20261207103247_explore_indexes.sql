-- For getting newest bookmarks
create index on bookmarks (created_at);

-- For getting followed users of a list
create index on bookmarks (url_ap_user_id) where url_ap_user_id is not null;
