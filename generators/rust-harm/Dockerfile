FROM docker.io/library/rust:1.100.1-slim@sha256:391b75c3f92c9be38199a8c5b93a4e05394f1b33e288aac99f327706f918a578
LABEL io.sysgraf.generator="rust-harm-v1" io.sysgraf.rust="1.100.1"
ENV CARGO_HOME=/work/cargo CARGO_TARGET_DIR=/work/target CARGO_TERM_COLOR=never
WORKDIR /work
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY tests ./tests
RUN cargo test --locked --no-run && mv /work/cargo /opt/cargo && mv /work/target /opt/target && rm -rf /work/* && chmod -R a+rX /opt/cargo /opt/target
USER 65534:65534
