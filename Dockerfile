# Use Alpine Linux for the final image
FROM alpine:latest as base

# Install necessary packages
RUN apk add --no-cache ca-certificates curl bash

RUN apk add --no-cache jq


# Set environment variables
ENV COREUM_CHAIN_ID="coreum-testnet-1"
ENV COREUM_DENOM="utestcore"
ENV CORED_NODE="https://full-node.testnet-1.coreum.dev:26657"
ENV COREUM_VERSION="v4.1.0"

ENV COREUM_CHAIN_ID_ARGS="--chain-id=$COREUM_CHAIN_ID"
ENV COREUM_NODE_ARGS="--node=$CORED_NODE"

ENV COREUM_HOME="/root/.core/$COREUM_CHAIN_ID"
ENV COREUM_BINARY_NAME="cored-linux-amd64"

# Create directories
RUN mkdir -p $COREUM_HOME/bin

# Download the cored binary
RUN curl -Lo $COREUM_HOME/bin/cored \
    "https://github.com/CoreumFoundation/coreum/releases/download/$COREUM_VERSION/$COREUM_BINARY_NAME"

# Make the binary executable
RUN chmod +x $COREUM_HOME/bin/cored

# Add the binary to PATH
ENV PATH="$PATH:$COREUM_HOME/bin"

# Expose ports
EXPOSE 26656 26657 9090 9091 1317 6060 26660

# Keep container running
CMD ["tail", "-f", "/dev/null"]