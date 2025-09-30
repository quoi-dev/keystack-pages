ALTER TABLE pages ADD COLUMN IF NOT EXISTS lang VARCHAR;

DROP INDEX IF EXISTS pages_site_uuid_path;

CREATE UNIQUE INDEX IF NOT EXISTS pages_site_uuid_path ON pages(site_uuid, path) WHERE lang IS NULL;
CREATE UNIQUE INDEX IF NOT EXISTS pages_site_uuid_path_lang ON pages(site_uuid, path, lang) WHERE lang IS NOT NULL;

ALTER TABLE sites ADD COLUMN IF NOT EXISTS fallback_lang VARCHAR;
