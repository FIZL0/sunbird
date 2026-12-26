# Sourced by the Linux guest and both VM builders. The caller owns the background jobs.
start_microcord() {
  local dcb=$1 profile=$2 files=$3
  export MICROCORD_PORT=$4
  export PGHOST="$PWD/pg"
  mkdir -p -m 700 "$profile"
  initdb -D "$PGHOST" -U sunbird -A trust --no-sync --locale=C -E UTF8 >/dev/null
  postgres -D "$PGHOST" -F -k "$PGHOST" -h '' >/dev/null 2>&1 &
  for i in {1..100}; do
    pg_isready -q -U sunbird -d postgres && break
    sleep .1
  done
  export PGUSER=sunbird
  export DCB__DATABASE__URL="postgres://sunbird@localhost/postgres?host=$PGHOST"
  DCB__API__BIND="127.0.0.1:$MICROCORD_PORT" RUST_LOG=off "$dcb" --config "$files/dcb.toml" >/dev/null 2>&1 &
  local server=$!
  for i in {1..200}; do
    kill -0 "$server" || { echo "Microcord failed to start" >&2; return 1; }
    if curl -fs "http://127.0.0.1:$MICROCORD_PORT/readyz" >/dev/null; then
      # The Mac builder needs to share its later VM request with the desktop user.
      (umask 077; python3 "$files/fixture.py" seed "$profile")
      return
    fi
    sleep .1
  done
  echo "Microcord did not become ready" >&2
  return 1
}

# A throwaway CA in the current folder, trusted through SSL_CERT_FILE only, and
# socat serving discord.com's names on 127.0.0.1:443 for Microcord on port $1.
start_tls_proxy() {
  export SSL_CERT_FILE=$PWD/ca.pem
  openssl req -x509 -newkey rsa:2048 -nodes -days 1 -subj /CN=Harness -keyout ca.key -out ca.pem 2>/dev/null
  openssl req -newkey rsa:2048 -nodes -subj /CN=discord.com -keyout leaf.key -out leaf.csr 2>/dev/null
  echo 'subjectAltName=DNS:discord.com,DNS:*.discord.com,DNS:*.discord.gg,DNS:*.discordapp.com,DNS:*.discordapp.net' >names
  openssl x509 -req -in leaf.csr -CA ca.pem -CAkey ca.key -CAcreateserial -days 1 -extfile names -out leaf.pem 2>/dev/null
  socat OPENSSL-LISTEN:443,bind=127.0.0.1,fork,reuseaddr,cert=leaf.pem,key=leaf.key,verify=0 "TCP:127.0.0.1:$1" 2>/dev/null &
}
