# =========================
# 1. Builder stage
# =========================
FROM oraclelinux:9 AS builder

# Install Rust + build tools
RUN dnf -y install \
    rust cargo gcc gcc-c++ make libaio wget unzip \
    oracle-instantclient-release-23ai-el9 && \
    dnf -y install \
    oracle-instantclient-basic oracle-instantclient-devel && \
    rm -rf /var/cache/dnf

# Set paths for build
ENV LD_LIBRARY_PATH="/usr/lib/oracle/23/client64/lib"
ENV PATH="/usr/lib/oracle/23/client64/bin:${PATH}"
ENV RUSTFLAGS="-L /usr/lib/oracle/23/client64/lib"

WORKDIR /app
COPY . .
COPY .cargo/config.toml /app/config.toml

# Build Rust binary
RUN cargo build --release

# =========================
# 2. Runtime stage
# =========================
FROM oraclelinux:9

RUN dnf -y install \
    oracle-instantclient-release-23ai-el9 && \
    dnf -y install \
    oracle-instantclient-basic oracle-instantclient-sqlplus && \
    rm -rf /var/cache/dnf

ENV LD_LIBRARY_PATH="/usr/lib/oracle/23/client64/lib"
ENV PATH="/usr/lib/oracle/23/client64/bin:${PATH}"

# Add Oracle client configuration (TNS Settings)
RUN mkdir -p /opt/oracle/instantclient/network/admin
COPY tnsnames.ora /opt/oracle/instantclient/network/admin/
ENV TNS_ADMIN=/opt/oracle/instantclient/network/admin

COPY --from=builder /app/target/release/rust-oci-oracle-database /usr/local/bin/rust-oci-oracle-database

CMD ["/usr/local/bin/rust-oci-oracle-database"]
