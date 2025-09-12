FROM maven:3-eclipse-temurin-17 as openapi

WORKDIR /app/mullvad-relay

COPY openapi-mullvad-client.json ./openapi-mullvad-client.json
RUN mkdir -p ./crates/mullvad-client

RUN mvn dependency:get -Dartifact=org.openapitools:openapi-generator-cli:7.14.0
RUN mvn dependency:copy -Dartifact=org.openapitools:openapi-generator-cli:7.14.0 -DoutputDirectory=./tools -Dmdep.stripVersion=true
RUN java -jar ./tools/openapi-generator-cli.jar generate --config ./openapi-mullvad-client.json

FROM rust:1.89 as build

ARG username=mullvadrelay
ARG group=mullvadrelay
ARG uid=1001
ARG gid=1001

RUN groupadd -g ${gid} ${group}
RUN useradd -M -u ${uid} -g ${gid} ${username}

WORKDIR /app/mullvad-relay

COPY --from=openapi /app/mullvad-relay/.generated/crates/mullvad-client/ ./.generated/crates/mullvad-client/

COPY  ./crates/ ./crates/
COPY  Cargo.toml Cargo.toml

RUN cargo install --path ./crates/mullvad-relay/ --root .

USER $UID:$GID

CMD ["./bin/mullvad-relay","serve"]
