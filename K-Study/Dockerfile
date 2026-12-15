# K-Study のサーバー。ビルドしてから、小さなイメージに入れる。
# 使い方: docker build -t kstudy-server . && docker run -p 8080:8080 -v kstudy-data:/data kstudy-server
FROM rust:1 AS build
RUN apt-get update && apt-get install -y --no-install-recommends cmake && rm -rf /var/lib/apt/lists/*
WORKDIR /src
COPY Cargo.toml ./
COPY core core
COPY store store
COPY server server
# ワークスペースの他のメンバー（Windows 専用の画面など）は、ここでは要らないので、メンバーから外す
RUN sed -i 's/members = .*/members = ["core", "store", "server"]/' Cargo.toml
RUN cargo build --release -p kstudy-server

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=build /src/target/release/kstudy-server /usr/local/bin/kstudy-server
# データベースは、ボリューム（/data）に置く。消えると、全員の同期データが消える
ENV KSTUDY_DB=/data/kstudy.db KSTUDY_ADDR=0.0.0.0:8080
VOLUME /data
EXPOSE 8080
CMD ["kstudy-server"]
