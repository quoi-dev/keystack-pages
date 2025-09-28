FROM alpine

RUN apk add --no-cache libgcc libressl

RUN adduser -D app

WORKDIR /opt/app

COPY target/release/keystack-pages ./
COPY dist ./dist

RUN chmod +x ./keystack-pages

USER app

EXPOSE 8080

ENTRYPOINT ["/opt/app/keystack-pages"]
