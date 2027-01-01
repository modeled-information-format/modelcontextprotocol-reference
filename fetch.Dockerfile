# The program with skopeo, for a program that is built with the feature `content-oci-fetch` and fetches
# its mounts from a registry. Build the image of the program first, with `Dockerfile`, and name it here:
# docker build --file fetch.Dockerfile --build-arg SERVER=mcpref --tag mcpref-fetch .
ARG SERVER=mcpref
FROM ${SERVER} AS server

# The official image of skopeo, which holds skopeo 1.25.1 on Fedora. The digest names it for every processor.
FROM quay.io/skopeo/stable@sha256:d7da12f9a34c38ad343a48abf5177dbc504b2dc0a5937edce90aaeb89d6db49a
COPY --from=server /server /usr/local/bin/server
# skopeo keeps what it remembers of a registry under the home folder, and the server makes the folder of
# each fetch under the folder for temporary files. Both are the one place that has to take writes.
ENV HOME=/tmp
# A number, as in the image of the program alone. Nothing in the image belongs to this one.
USER 65532:65532
ENTRYPOINT ["/usr/local/bin/server"]
# only: stdio
CMD ["stdio"]
# end: stdio
