# Rust Object Store

A very simple object store written in Rust

You can:

- Download files by a `GET` request to `/api/objects/<path>/<to>/<file.txt>`
- Upload a file (root only) by a `POST` request to `/api/objects/<file.txt>`
- List dir contents (root only) by doing a `GET` request to `/api/objects`
