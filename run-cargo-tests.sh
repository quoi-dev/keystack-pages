#!/usr/bin/env sh
DB_NAME="keystack_auth_test_$(uuidgen)"
echo "Postgres database: $DB_NAME"
psql -v ON_ERROR_STOP=1 -d postgres -c "CREATE DATABASE \"$DB_NAME\"" || exit $?
cleanup() {
	psql -v ON_ERROR_STOP=1 -d postgres -c "DROP DATABASE \"$DB_NAME\"" || exit $?
}
trap cleanup EXIT INT TERM HUP
if [ -z "$PGHOST" ] || [ -z "$PGUSER" ] || [ -z "$PGPASSWORD" ]; then
	export TEST_DATABASE_URL="postgres:///$DB_NAME"
else
	export TEST_DATABASE_URL="postgres://$PGUSER:$PGPASSWORD@$PGHOST:${PGPORT:-5432}/$DB_NAME"
fi
cargo test || exit $?
