create table list_follows (
    id uuid primary key
        default gen_random_uuid()
        not null,
    list_id uuid
        references lists(id)
        not null,
    bookmark_id uuid
        references bookmarks(id)
        not null,
    followed_ap_user_id uuid
        references ap_users(id)
        not null,

    -- each list can only follow a user once.
    unique (list_id, bookmark_id)
);
