# The web CI job builds dist first; compilers are not shipped in the image.
# Pinned by digest: a tag can be moved, and this can't. Dependabot proposes newer ones.
FROM nginx:stable-alpine-slim@sha256:2192246648c6f5e77d39051cc572201eca0eb006a4bad0347eeab4768415b682 AS server
COPY deploy/nginx.conf deploy/security-headers.conf /etc/nginx/
COPY dist/ /out/usr/share/nginx/html/
# Take the library fixes that are newer than the pinned image, then collect what serving needs and nothing else.
RUN set -eu; \
  test -s /out/usr/share/nginx/html/version.json; \
  apk upgrade --no-cache; \
  apk info -v | sort; \
  nginx -t; \
  find /out -type f \( -name '*.wasm' -o -name '*.js' -o -name '*.css' -o -name '*.vdf' -o -name '*.txt' \) -exec gzip -9 -k {} \; ; \
  chmod -R a=rX /out; \
  for file in /usr/sbin/nginx $(/lib/ld-musl-*.so.1 --list /usr/sbin/nginx | grep -o '/[^ ]*'); do \
    install -D -m 555 "$file" "/out$file"; \
  done; \
  for file in nginx.conf security-headers.conf mime.types; do \
    install -D -m 444 "/etc/nginx/$file" "/out/etc/nginx/$file"; \
  done; \
  install -d -m 1777 /out/tmp

# No shell, package manager or downloader: whoever broke into Nginx would find nothing to go on with.
# That leaves nothing to run a HEALTHCHECK with either. /healthz answers a monitor from outside.
FROM scratch
ARG REVISION
ARG SOURCE
ARG LAYOUTS
LABEL org.opencontainers.image.title="Ibex binding viewer"
LABEL org.opencontainers.image.revision=$REVISION
LABEL org.opencontainers.image.source=$SOURCE
LABEL layouts=$LAYOUTS
COPY --from=server /out/ /
USER 101:101
# An image whose Nginx can't start is never finished, so it can't replace one that works.
RUN ["/usr/sbin/nginx", "-v"]
EXPOSE 8080
STOPSIGNAL SIGQUIT
ENTRYPOINT ["/usr/sbin/nginx", "-e", "stderr", "-g", "daemon off;"]
