include .env
export

.PHONY: dev dev-setup prod db-connect db-reset

dev:
	npm run dev

dev-setup:
	npm install && cargo install sqlx-cli --no-default-features --features native-tls,postgres && cd web && npm install && cd ../server && cargo fetch

prod:
	npm run prod

gen:
	npm run gen

db-connect:
	psql "$$DATABASE_URL"

db-reset:
	psql "$$DATABASE_URL" -v ON_ERROR_STOP=1 -c "DROP SCHEMA IF EXISTS public CASCADE; CREATE SCHEMA public;"
	sqlx migrate run --source server/migrations

sort-files:
	python tools/sort_csv.py
	python tools/sort_messages_json.py
