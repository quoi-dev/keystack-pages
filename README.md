# Keystack Pages

Content Management System (CMS)

## Features

- Sign-in via OAuth 2.0 provider
  (preferably [KeyStack Auth](https://github.com/quoi-dev/keystack-auth))
- Multi-site support (distinguished via `Host` header)
- HTML and plain text pages
- Specify any page path
  (except for `/static/`, `/uploads/` and `/api/`)
- Image uploading to S3-compatible storage
- Favicons
- Page collections (add pages to collection, setup order and 
  insert collection index with optional pagination into other pages)
- Optional page teasers to display inside collection index
- Google Site Tag with optional privacy policy and 
  Cookie consent popup
- Grammar and spelling check via LanguageTool

## Configuration

### Backend environment variables

- `BIND_ADDRESS` (optional) - server bind address
  (e.g. `0.0.0.0:8080`, default value is `127.0.0.1:8080`)
- `ADMIN_BIND_ADDRESS` (optional) - admin UI server bind address
  (e.g. `0.0.0.0:8081`, default value is `127.0.0.1:8081`)
- `DATABASE_URL` (required) - database connection string
  (e.g. `postgres://user:password@host:port/db`)
- `OAUTH_CLIENT_ID` (required) - OAuth client id,
- `OAUTH_CLIENT_SECRET` (required) - OAuth client secret
  (used when calling token info endpoint)
- `OAUTH_AUTHORIZE_URL` (required) - OAuth authorize page url
- `OAUTH_TOKEN_ENDPOINT_URL` (required) - OAuth token endpoint url
- `OAUTH_TOKEN_INFO_ENDPOINT_URL` (required) - OAuth token info endpoint url
- `OAUTH_USER_PROFILE_URL` (optional) - URL to the page where user can edit his profile
- `MAX_UPLOAD_SIZE` (optional) - Maximum file upload size in bytes (defaults to 10 MiB)
- `S3_ENDPOINT` (optional) - S3 endpoint URL (defaults to AWS).
  If set, path-style is used for access S3. 
  Needed for non-AWS S3-compatible providers
- `S3_REGION` (optional) - S3 region, defaults to `us-east-1`
- `S3_ACCESS_KEY` (required) - S3 access key
- `S3_SECRET_KEY` (required) - S3 secret key
- `S3_BUCKET` (required) - S3 bucket name for file uploads
- `UPLOAD_PATHS_SECRET` (required) - Secret key to encrypt upload paths.
  Recommended 32+ alphanumeric random characters. Change will invalidate
  all uploaded file references
- `HTTP_CLIENT_TIMEOUT` (optional) - Timeout in seconds 
  applied when calling OAuth provider or LanguageTool.
  Defaults to 60 seconds
- `LANGUAGE_TOOL_AUTH` (optional) - `Authorization` header value
  to be set when calling LanguageTool API. If not set,
  LanguageTool considered as be available without authentication
- `LANGUAGE_TOOL_URL` (optional) - LanguageTool `/v2/check` exact
  endpoint url. If not set, grammar and spelling check won't be
  available

## Tech stack

### Backend

- Rust
- Axum
- Sqlx
- Postgres

### Frontend

- TypeScript
- React
- React Router
- @hey-api/openapi-ts
- CKEditor 5

## Tips and tricks

### Install frontend dependencies

```shell
npm install -g pnpm # If missing
pnpm install
```

### Build frontend

```shell
pnpm openapi-ts # First time or if OpenAPI spec was changed
pnpm build
```

### Format code

```shell
cargo fmt
pnpm format
```

### Use shipped git hooks

```shell
git config --local core.hooksPath .githooks/
```

Pre-commit hook runs code formatting utilities before each commit

## AI agent instructions

AI agents can find project instructions in [AGENTS.md](/AGENTS.md) file
