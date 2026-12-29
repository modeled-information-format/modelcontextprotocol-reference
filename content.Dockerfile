# The content alone, for a platform to mount as a read-only folder. Build it with the folder `content`
# as its context: docker build --file content.Dockerfile --tag mcpref-content content
FROM scratch
COPY . /
