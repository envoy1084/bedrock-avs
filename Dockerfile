FROM node:22.6-slim

# Optional: speed up builds and reduce size
ENV NODE_ENV=production

# Install only what's necessary
RUN apt-get update && apt-get install -y \
    curl ca-certificates && \
    npm install -g npm@10.5.0 && \
    npm install -g @othentic/cli @othentic/node && \
    apt-get remove -y curl && \
    apt-get autoremove -y && \
    rm -rf /var/lib/apt/lists/* /root/.npm

WORKDIR /app

ENTRYPOINT ["otnode"]
