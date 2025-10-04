ALTER TABLE sites ADD COLUMN IF NOT EXISTS favicon_url VARCHAR;
ALTER TABLE sites ADD COLUMN IF NOT EXISTS favicon_file_uuid UUID
	REFERENCES files(uuid) ON UPDATE CASCADE ON DELETE SET NULL;

CREATE INDEX IF NOT EXISTS sites_favicon_file_uuid ON sites(favicon_file_uuid);
