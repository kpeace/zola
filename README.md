# Zola - Blogging over Nostr

Zola is a tool to create a blog over Nostr. It's heavily inspired by Hugo. The name "Zola" was chosen due to the (mis?)conception that Hugo was named after the French author Victor Hugo. So the name Zola was chosen after the French author Amil Zola.

The idea is that this tool will evolve to implement uploading static pages to some decentralized storage ([Arweave](https://arweave.org/)?), including style sheets and send the actual posts to Nostr relays.

Currently only post sending is implemented.

## Building
```
cargo build release
```

## Running
### List options
```
zola --help
Usage: zola <COMMAND>

Commands:
  new     Adds posts/documents to blog/site
  deploy  Deploy blog/site to Nostr relays
  help    Print this message or the help of the given subcommand(s)

Options:
  -h, --help     Print help
  -V, --version  Print version
```

### Add content
```
zola new --help
Adds posts/documents to blog/site

Usage: zola new [OPTIONS] --title <TITLE> --content-dir <DIR>

Options:
  -t, --title <TITLE>      post title. Will be the title tag and the name of the file
  -c, --content-dir <DIR>  path in which to place the new post
  -d, --date <DATE>        optional date for post in RFC 3339 format. Default: now()
  -f, --force              overide file if it already exists
  -h, --help               Print help
  -V, --version            Print version
```

Example:
```
zola new --title "My First Post" --content-dir blog/content/posts
```

Will create a file `My-First-Post.md` in `blog/content/posts` with the content
```
+++
title = My First Post
date = 2024-10-24T09:21:58.358636606+00:00
hashtags =
draft = true
+++
# My First Post
```

Tags between the `+++` will be used as tags for the Nostr Message

### Deploying blog to Nostr
```
zola deploy --help
Deploy blog/site to Nostr relays

Usage: zola deploy [OPTIONS] --private-key <PRIVATE_KEY> --path <DIR>

Options:
  -k, --private-key <PRIVATE_KEY>
  -d, --path <DIR>
  -r, --relays <RELAYS>
  -p, --print                      prints events before sending
  -h, --help                       Print help
  -V, --version                    Print version
```

Example:
```
zola deploy --private-key <private_key> --path blog/content/posts --relays wss:/relay.damus.io
```

Will generate Nostr long form events (NIP-23) for each file ending with .md in `blog/content/posts` and send them to `wss:/relay.damus.io`

