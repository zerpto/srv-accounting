# Builds the accounting image locally. Run `make help`. Needs Docker with BuildKit (buildx).
#
#   make build-dev     fast build (no LTO) with zerpto-proto and @zerpto/ui from the local checkouts; tag :dev
#   make build-prod    release build (fat LTO) with both from their GitHub tags; tag :<version>
#
# TEMPORARY, while the contracts and web.ui are unstable: service/Cargo.toml has zerpto-proto and
# federation/package.json has @zerpto/ui as local paths, so the dev build gets them through the named
# build contexts `contract.proto` and `web.ui`, and the prod build switches them to the git tags inside
# the build (see the Dockerfile header, scripts/proto-git.sh and scripts/ui-git.sh).
#
# The GitHub token (build secret GIT_AUTH_TOKEN, never stored in the image) comes from the
# environment variable GIT_AUTH_TOKEN, or from the file named by GIT_AUTH_TOKEN_FILE. With neither,
# no secret is passed, which works only while every repository the build reads is public.

SERVICE ?= accounting
IMAGE ?= zerpto/$(SERVICE)

# Where contract.proto is checked out (build-dev).
CONTRACT_PROTO_DIR ?= ../contract.proto

# Where web.ui is checked out (build-dev).
WEB_UI_DIR ?= ../web.ui

# The zerpto-proto tag build-prod uses: the one in the commented git line of service/Cargo.toml, or
# v0.1.2. The tag must exist on GitHub and contain the protos the service uses (accounting.proto),
# or the build fails; pushing it is up to you.
PROTO_TAG ?= $(or $(shell sed -n 's/.*contract-proto", tag = "\(v[^"]*\)".*/\1/p' service/Cargo.toml | head -n 1),v0.1.2)

# The web.ui tag build-prod uses for @zerpto/ui. It must be pushed to GitHub and contain the document
# kit (DocumentPage, HeroNameField, RichPicker), or the build fails; tag and push web.ui first.
UI_TAG ?= v0.1.1

# The tag of the production image: the repository version (scripts/version.py).
IMAGE_TAG ?= $(shell python3 scripts/version.py)

# Passed to docker build as is, for example DOCKER_BUILD_ARGS="--no-cache --progress=plain".
DOCKER_BUILD_ARGS ?=

COMMA := ,
SECRET := $(if $(GIT_AUTH_TOKEN_FILE),--secret id=GIT_AUTH_TOKEN$(COMMA)src=$(GIT_AUTH_TOKEN_FILE),$(if $(GIT_AUTH_TOKEN),--secret id=GIT_AUTH_TOKEN,))

.PHONY: help build build-dev build-prod

help:
	@echo "make build-dev    fast image $(IMAGE):dev; zerpto-proto from $(CONTRACT_PROTO_DIR), @zerpto/ui from $(WEB_UI_DIR)"
	@echo "make build-prod   release image $(IMAGE):$(IMAGE_TAG); zerpto-proto from the GitHub tag $(PROTO_TAG), @zerpto/ui from $(UI_TAG)"
	@echo "make build        same as build-dev"
	@echo ""
	@echo "Variables: CONTRACT_PROTO_DIR, WEB_UI_DIR, PROTO_TAG, UI_TAG, IMAGE_TAG, IMAGE, DOCKER_BUILD_ARGS,"
	@echo "GIT_AUTH_TOKEN (environment) or GIT_AUTH_TOKEN_FILE (path to a file holding the token)."
	@echo "The tag $(PROTO_TAG) must exist on GitHub and contain accounting.proto; $(UI_TAG) must contain the document kit."

build: build-dev

build-dev:
	docker build \
		--build-context contract.proto=$(CONTRACT_PROTO_DIR) \
		--build-context web.ui=$(WEB_UI_DIR) \
		--build-arg PRODUCTION=false \
		$(SECRET) \
		$(DOCKER_BUILD_ARGS) \
		-t $(IMAGE):dev .

build-prod:
	@test -n "$(PROTO_TAG)" || { echo "PROTO_TAG is empty: set it, for example make build-prod PROTO_TAG=v0.1.2"; exit 1; }
	@test -n "$(IMAGE_TAG)" || { echo "IMAGE_TAG is empty: set it, for example make build-prod IMAGE_TAG=0.1.0"; exit 1; }
	@test -n "$(UI_TAG)" || { echo "UI_TAG is empty: set it, for example make build-prod UI_TAG=v0.1.1"; exit 1; }
	docker build \
		--build-arg PRODUCTION=true \
		--build-arg PROTO_SOURCE=git \
		--build-arg PROTO_TAG=$(PROTO_TAG) \
		--build-arg UI_SOURCE=git \
		--build-arg UI_TAG=$(UI_TAG) \
		$(SECRET) \
		$(DOCKER_BUILD_ARGS) \
		-t $(IMAGE):$(IMAGE_TAG) .
