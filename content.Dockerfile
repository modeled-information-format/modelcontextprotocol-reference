# The content alone, for a platform to mount as a read-only folder. Build it with the folder `content`
# as its context: docker build --file content.Dockerfile --tag mcpref-content content
FROM scratch
# The server runs as another user, who has to be able to read files that only their owner can read here.
COPY --chmod=755 . /
