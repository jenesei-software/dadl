#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CERT_REL_DIR=".postgres-tls-certs"
CERTS_DIR="$ROOT_DIR/$CERT_REL_DIR"
CERT_VOLUME="dadl-postgres-tls-certs"
cd "$ROOT_DIR"

if ! command -v openssl >/dev/null 2>&1; then
  echo "error: openssl is required to generate TLS test certificates" >&2
  exit 1
fi
if ! command -v docker >/dev/null 2>&1; then
  echo "error: docker is required for the TLS PostgreSQL test service" >&2
  exit 1
fi

run_openssl() {
  MSYS_NO_PATHCONV=1 openssl "$@"
}

case "${1:-}" in
  up)
    mkdir -p "$CERTS_DIR"
    if [ ! -f "$CERTS_DIR/ca.crt" ] || [ ! -f "$CERTS_DIR/server.crt" ] || [ ! -f "$CERTS_DIR/server.key" ]; then
      run_openssl req -x509 -newkey rsa:2048 -nodes \
        -keyout "$CERT_REL_DIR/ca.key" -out "$CERT_REL_DIR/ca.crt" \
        -days 3650 -subj "/CN=DADL Test CA" >/dev/null 2>&1
      run_openssl req -newkey rsa:2048 -nodes \
        -keyout "$CERT_REL_DIR/server.key" -out "$CERT_REL_DIR/server.csr" \
        -subj "/CN=localhost" >/dev/null 2>&1
      cat > "$CERTS_DIR/server.ext" <<'EOF'
subjectAltName=DNS:localhost,IP:127.0.0.1
extendedKeyUsage=serverAuth
EOF
      run_openssl x509 -req -in "$CERT_REL_DIR/server.csr" \
        -CA "$CERT_REL_DIR/ca.crt" -CAkey "$CERT_REL_DIR/ca.key" -CAcreateserial \
        -out "$CERT_REL_DIR/server.crt" -days 3650 \
        -extfile "$CERT_REL_DIR/server.ext" >/dev/null 2>&1
    fi
    docker volume create "$CERT_VOLUME" >/dev/null
    CERT_HOST_PATH="$CERTS_DIR"
    if command -v cygpath >/dev/null 2>&1; then
      CERT_HOST_PATH="$(cygpath -w "$CERTS_DIR")"
    fi
    MSYS_NO_PATHCONV=1 docker run --rm --user root --entrypoint sh \
      -v "$CERT_HOST_PATH:/src:ro" -v "$CERT_VOLUME:/certs" \
      postgres:17-alpine -c \
      "cp /src/ca.crt /src/server.crt /src/server.key /certs/ && chown postgres:postgres /certs/* && chmod 600 /certs/server.key && chmod 644 /certs/server.crt /certs/ca.crt" >/dev/null
    docker compose -f "$ROOT_DIR/compose.tls.yaml" up -d --wait
    docker compose -f "$ROOT_DIR/compose.tls.yaml" exec -T postgres-tls \
      sh -c "psql -U postgres -d postgres -tAc \"SELECT 1 FROM pg_database WHERE datname='dadl_test'\" | grep -q 1 || psql -U postgres -d postgres -c 'CREATE DATABASE dadl_test'" >/dev/null
    CA_DISPLAY="$CERTS_DIR/ca.crt"
    if command -v cygpath >/dev/null 2>&1; then
      CA_DISPLAY="$(cygpath -w "$CA_DISPLAY")"
    fi
    echo "TLS PostgreSQL ready on localhost:55433"
    echo "DADL_TEST_TLS_DATABASE_URL=postgres://postgres:postgres@localhost:55433/dadl_test"
    echo "DADL_TEST_TLS_CA_CERT=$CA_DISPLAY"
    ;;
  down)
    docker compose -f "$ROOT_DIR/compose.tls.yaml" down -v
    ;;
  *)
    echo "usage: $0 up|down" >&2
    exit 2
    ;;
esac
