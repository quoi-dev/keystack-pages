CREATE TABLE IF NOT EXISTS collections (
	uuid UUID PRIMARY KEY DEFAULT uuidv7(),
	site_uuid UUID NOT NULL REFERENCES sites(uuid) ON UPDATE CASCADE ON DELETE CASCADE,
	name VARCHAR NOT NULL,
	created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS collections_site_uuid ON collections(site_uuid);

CREATE TABLE IF NOT EXISTS collection_pages (
	collection_uuid UUID NOT NULL REFERENCES collections(uuid) ON UPDATE CASCADE ON DELETE CASCADE,
	page_uuid UUID NOT NULL REFERENCES pages(uuid) ON UPDATE CASCADE ON DELETE CASCADE,
	position INTEGER,
	created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,

	PRIMARY KEY (collection_uuid, page_uuid)
);

CREATE INDEX IF NOT EXISTS collection_pages_page_uuid ON collection_pages(page_uuid);
