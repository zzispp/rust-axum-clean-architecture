if docker container inspect diesel_postgres >/dev/null 2>&1; then
  docker rm -f diesel_postgres
fi
docker pull postgres:14
docker run --rm -P -p 127.0.0.1:5432:5432 -e POSTGRES_PASSWORD="1234" -d --name diesel_postgres postgres:14
echo DATABASE_URL=postgresql://postgres:1234@127.0.0.1:5432/postgres > .env
