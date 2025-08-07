# Multi-stage build
FROM rust:1.82 as builder

WORKDIR /app
COPY . .

# Build the application
RUN cargo build --release

# Final stage
FROM debian:bookworm-slim

# Create non-root user
RUN useradd --create-home --shell /bin/bash app
USER app
WORKDIR /home/app

# Copy the binary from builder stage
COPY --from=builder /app/target/release/hello-rust .

# Expose port
EXPOSE 8080

# Run the application
CMD ["./hello-rust"]
