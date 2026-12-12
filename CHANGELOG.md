# ties Changelog

*This file is exclusively authored by humans.*

[If you like ties, speed up development by supporting us via GitHub Sponsors!](https://github.com/sponsors/raffomania)

## Unreleased

### Feeds

Ties now serves atom feeds for users' profiles and for bookmark lists.
You can simply paste the URL of a user or a list into your feed reader and it will discover the feed. Alternatively, you can use the little "copy feed link" button on a user profile or list page to get the feed URL directly.

## 0.4.0

_Released on 2026-11-02_

### 💌 Invites

You can now invite other people to your ties server! To get started, head to your ties start page and click "Invite a user". You can then send them a link which they'll use to set up their account.

We hope that an invite-only system will result in less spam than open signups.

### ⚡ One-click Bookmarking

Adding a bookmark now requires only the URL.
After submission, you'll be directed to the edit form where you can set the bookmark title and assign it to lists.
Bookmarks are not published until they are added to a public list.

### Bugfixes

- Fix an error preventing bookmarks from being deleted.
- Only add the `Secure` flag to session cookies when the `BASE_URL` uses `https://`.

### Security

- The demo signup page allowed anyone to create an account even when demo mode was disabled. This is now fixed.
  To check if any unauthorized users were created, you can use this command for the default docker-compose file:

      docker-compose exec db psql ties ties -c 'select username from users;'

  Check the resulting list of usernames for any users other than the admin user you've configured. Ties does not yet support deleting users - if you need this, please open an issue!
- Update all dependencies, fixing [a vulnerability in quinn-proto](https://github.com/advisories/GHSA-4w2j-m93h-cj5j) and a [a vulnerability in rustls](https://github.com/advisories/GHSA-2mjx-qc3c-rqvc)
- Tighten rules for connections between links. Connections from private lists, or to private bookmarks may now be made by their owner only.
- Update the container to remove compromised CA certificates

## 0.3.0

_Released on 2026-07-24_

It's recommended to upgrade to this version as soon as possible since it contains a fix for a security vulnerability that might cause bookmark loss.

### Security

- Added a missing permission check when deleting bookmarks. Previously, unauthenticated users could delete any bookmark they knew the ID of. Now, only a bookmark's owner can delete it.

### Breaking Changes

- Ties now requires a minimum Rust version of 1.91.0 to compile.

### Better Bookmark Creation & Editing

- New page for editing bookmark titles (including the option to use the fetched title from the remote site), as well as quickly adding/removing them to lists.
- Updated bookmark titles are sent to federating servers.

### Light Mode

Depending on your browser/system setting, ties will now display in light mode. This is to prevent jarring changes when switching from other, light-mode sites to ties, and to increase legibility.

### Bugfixes

- Session lifetimes are now renewed on activity. Previously, you would get logged out two weeks after logging in, no matter what. Now, you'll only be logged out after two weeks of inactivity.

## 0.2.1

_Released on 2026-05-07_

[You can now support ties development via GitHub Sponsors!](https://github.com/sponsors/raffomania)

### Docs

- Add a small note to the README explaining that we use REUSE for specifying licenses, and that the code is licensed under AGPL.
- Add a document outlining [Values and Goals](https://github.com/raffomania/ties/blob/main/doc/values-goals.md) of the project.

### Bugfixes

- Fix the example docker-compose file not working because of a left-over healthcheck declaration. Thanks for the report, @christian-heusel!

### Internals

- Upgrade dependencies (the new versions contain a few security fixes, although none of the fixes are necessary for ties due to the way we use the dependencies).
- Remove github actions caching for release builds entirely to reduce the potential for cache poisoning attacks. Previously, the cache would get written, but not read, when doing release builds.

## 0.2.0

_Released on 2026-03-20_

linkblocks is now named **ties**!

### Breaking Changes / Operation Notes

- The container is now at `ghcr.io/raffomania/ties`.
- For development environments, if you want to use the new recommended development URL of `ties.localhost`, you'll have to update `BASE_URL` in your `.env` file, `rm -r ./development_cert` and run `just development cert`.
- The backend will now make requests to external hosts based on user input. [SSRF](https://owasp.org/www-community/attacks/Server_Side_Request_Forgery) protection is in place. Nonetheless, please consider how this may interact with your server-side networking setup, and make sure the ties backend does not have network access to private resources.

### 📚 Bookmark Archiving

Bookmarked websites are now fetched, converted into a readable version, and saved in the database. Click a bookmark headline to view its archived text.
Media and other resources such as images, styles or scripts are not archived.

When you update to this release and start the server, all your existing bookmarks will be automatically archived in the background.

### 🔎 Bookmark Search

Search through bookmark titles, URLs and archived text content using the search bar at the top of every page.

### 🔗 Backlinks

Lists now have a "Backlinks" section at the top, allowing you to quickly navigate through your knowledge graph.

### Features

- Add total bookmark and list count to index page.
- Move logout button to index page to make sidebar less noisy.
- Add the ties logo to the login and index pages, and add a favicon.
- Use a darker background for page header sections to distinguish them from pages' main content.
- Add the ties version and a link to the source code at the bottom of the start page.
- Options in the CLI help are now grouped by category.
- There's a new `version` CLI command for printing the version of ties you're running.

### Bugfixes

- Fix missing spaces around some labels in the UI ([#206](https://github.com/raffomania/ties/issues/206))
- Fix the incorrect link to the page for installing the bookmarklet by moving the installation instructions to the start page.
- Fix demo mode not deleting data from all tables.
- Remove old container before building new one in `just build-podman-container` task.

### Docs

- Mention the `latest` tag in the deployment guide.
- In the deployment guide and CLI help, mention that it's not supported to change the `BASE_URL` once accounts have been created.
- Add a contribution guide.

### Internals

- Update all dependencies.
- Make error handling more robust for unauthenticated requests that need to get redirected to login ([#204](https://github.com/raffomania/ties/pull/204), thanks @danilax86!)
- Add live reloading in development.
- Decrease the time it takes to reload the server in watch mode.
- Check formatting in CI.
- Disable htmf formatter and return unformatted HTML in debug mode as well. The formatter introduced whitespace changes that resulted in rendering differences between debug and release modes.
- Replace our own `serde_qs` query extractor wrapper with the one provided by `serde_qs`.
- Install CA Certificates in the container to allow making TLS network requests.

## 0.1.0

_Released on 2025-11-23_

This is the initial release of linkblocks!
A lot of groundwork has been laid for federating with other services, and posting bookmarks to Mastodon is the first fruit of that labor available with this release. For an example, check out [rafael@ties.rafa.ee](https://mstdn.io/@rafael@ties.rafa.ee), or try it with [the linkblocks demo](https://linkblocks.rafa.ee).

linkblocks is now quite stable, and I've been using it for myself for over a year.
Of course there are still some rough edges, and tons of features I'd like to add, so watch this space!

### Features

- Post bookmarks to Mastodon: any bookmark added to a public list is considered public and will show up in the timeline.
- Look up linkblocks user handles via webfinger. This should work on most fediverse platforms, and was tested with Lemmy.
- See all public lists of a user on the new profile page.
- Organize bookmarks using lists with arbitrary nesting.
- Single-sign-on: Register and log in via OIDC.
- Add new bookmarks with a single click using the bookmarklet.
- Deploy it as a single binary, with PostgreSQL as the only dependency.
