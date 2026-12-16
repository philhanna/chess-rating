# syntax=docker/dockerfile:1

FROM rust:1-slim-bookworm AS build

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY tests ./tests
RUN cargo build --release --locked

FROM debian:bookworm-slim

ENV HOME=/home/rating

RUN groupadd --system rating \
    && useradd --system --gid rating --create-home --home-dir /home/rating rating \
    && mkdir -p /home/rating/.config/chess-rating \
    && chown -R rating:rating /home/rating

COPY --from=build /app/target/release/rating /usr/local/bin/rating

USER rating

ENTRYPOINT ["rating"]
CMD ["--help"]
