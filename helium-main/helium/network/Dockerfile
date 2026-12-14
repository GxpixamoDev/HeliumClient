FROM node:22-alpine
WORKDIR /app/party
COPY party/package*.json ./
RUN npm ci --omit=dev --ignore-scripts --no-audit --no-fund && mkdir /var/lib/helium && chown node:node /var/lib/helium
COPY party/directory.mjs party/wardrove-service.mjs party/profile.mjs party/room.mjs party/game-link.mjs party/party-markers.mjs ./
COPY brand/mark-256.png ../brand/mark-256.png
USER node
ENV HELIUM_DIRECTORY_DATA=/var/lib/helium
CMD ["node","directory.mjs"]
