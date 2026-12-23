# The web CI job builds dist first; compilers are not shipped in the image.
# Pinned by digest: a tag can be moved, and this can't. Dependabot proposes newer ones.
FROM nginx:stable-alpine-slim@sha256:2192246648c6f5e77d39051cc572201eca0eb006a4bad0347eeab4768415b682
ARG REVISION
ARG SOURCE
LABEL org.opencontainers.image.title="Ibex binding viewer"
LABEL org.opencontainers.image.revision=$REVISION
LABEL org.opencontainers.image.source=$SOURCE
COPY deploy/nginx.conf deploy/security-headers.conf /etc/nginx/
RUN rm -rf /usr/share/nginx/html /etc/nginx/conf.d /docker-entrypoint.d /docker-entrypoint.sh
COPY dist/ /usr/share/nginx/html/
# Nothing the server runs as can change what it serves.
RUN test -s /usr/share/nginx/html/version.json \
  && find /usr/share/nginx/html -type f \( -name '*.wasm' -o -name '*.js' -o -name '*.css' -o -name '*.vdf' -o -name '*.txt' \) -exec gzip -9 -k {} \; \
  && chown -R root:root /usr/share/nginx/html \
  && chmod -R a=rX /usr/share/nginx/html \
  && nginx -t \
  && rm -rf /tmp/*
USER 101:101
EXPOSE 8080
HEALTHCHECK --interval=15s --timeout=3s --start-period=10s --retries=3 \
  CMD wget -q -O /dev/null http://127.0.0.1:8080/healthz || exit 1
ENTRYPOINT ["nginx", "-g", "daemon off;"]
