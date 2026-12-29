#!/usr/bin/env -S make -f
# SPDX-FileCopyrightText: 2024 Philipp Micheel <bbx0+borgreport@bitdevs.de>
# SPDX-License-Identifier: GPL-3.0-or-later

# Makefile to manage release artifacts for borgreport
#
# Usage:
#	Build and Install:
#		make prepare
#		make build
#		make PREFIX=/usr install
#
#	Run the linter:
#		make lint
#
#	Run tests:
#		make test
#		make test-all
#
#	Make all release packages in target/dist/$(version):
#		make assets
#		make dist
#
#	> Make source tarball:
#		make assets
#		make crate
#		make ALLOW_DIRTY=1 crate	(for testing with uncommitted changes)
#
#	> Make static binaries:
#		make static
#
#	> Make static distribution packages:
#		make assets
#		make deb
#		make rpm
#
##

.SUFFIXES:
SHELL		= /bin/sh

# External Binaries (except cargo built-in commands and GNU core utilities)
ASCIIDOCTOR			:= asciidoctor
CARGO				:= cargo
CARGO-ABOUT			:= cargo about
CARGO-CLIPPY		:= cargo clippy
CARGO-DEB 			:= cargo deb
CARGO-DENY			:= cargo deny
CARGO-GENERATE-RPM	:= cargo generate-rpm
CARGO-MSRV			:= cargo msrv
CARGO-UPGRADE		:= cargo upgrade
GREP 				:= grep
LLD					:= lld
MINISIGN			:= minisign
REUSE 				:= reuse
RUSTC				:= rustc
SED					:= sed
TAR					:= tar
UPX					:= upx

# Install commands
INSTALL			:= install
INSTALL_PROGRAM	:= $(INSTALL)
INSTALL_DATA	:= $(INSTALL) -m 644

# Common prefix for installation directories
PREFIX		:= /usr/local
prefix		:= $(PREFIX)
exec_prefix	:= $(prefix)
bindir		:= $(exec_prefix)/bin
datarootdir	:= $(prefix)/share
datadir		:= $(datarootdir)
mandir		:= $(datarootdir)/man
man1dir		:= $(mandir)/man1

# Shell completion directories
bash_comp_dir	:= $(datadir)/bash-completion/completions
elv_comp_dir	:= $(datadir)/elvish/lib
fish_comp_dir	:= $(datadir)/fish/vendor_completions.d
zsh_comp_dir	:= $(datadir)/zsh/site-functions

# Systemd directories
sd_system_service_dir	:= $(prefix)/lib/systemd/system
sd_user_service_dir		:= $(prefix)/lib/systemd/user

# Generated and static assets
shell_completions := _borgreport borgreport.bash borgreport.elv borgreport.fish
generated_assets := assets/man/borgreport.1 $(addprefix assets/shell_completions/,$(shell_completions))
static_assets := assets/Makefile assets/man/borgreport.1.adoc $(addprefix assets/systemd/,borgreport.service borgreport.timer) LICENSE LICENSE-THIRD-PARTY.md README.md CHANGELOG.md

# cargo get package.version
version ?= $(shell $(GREP) --perl-regexp --only-matching --max-count 1 -e '(?<=(^version = "))(.*)(?=("$$))' Cargo.toml)
native_target_triple = $(shell $(RUSTC) -vV | $(SED) -n 's/host: //p')

# Configure the first (= default) target with name "all" and map it to run "prepare" before "build".
# Does not depend on "assets", as all artifacts should be pre-generated and be part of the source.
.PHONY: all
all: prepare .WAIT build;

# Helper target to always invoke cargo for binaries. It tracks changed sources directly.
.PHONY: FORCE
FORCE:

# Pull the native sources only
.PHONY: prepare
prepare:
	$(CARGO) fetch --locked --target $(native_target_triple)

# Generate a native release build
.PHONY: build
build: target/release/borgreport;
target/release/borgreport: FORCE
	$(CARGO) build --frozen --release

# Install the native release (assets are pre-generated)
# Does not depend on the build to not invoke cargo as root.
.PHONY: install
install:
	@$(INSTALL_PROGRAM) --verbose -D -t $(DESTDIR)$(bindir) target/release/borgreport
	@$(INSTALL_DATA) --verbose -D -t $(DESTDIR)$(man1dir) assets/man/borgreport.1
	@$(INSTALL_DATA) --verbose -D -t $(DESTDIR)$(bash_comp_dir) assets/shell_completions/borgreport.bash
	@$(INSTALL_DATA) --verbose -D -t $(DESTDIR)$(elv_comp_dir) assets/shell_completions/borgreport.elv
	@$(INSTALL_DATA) --verbose -D -t $(DESTDIR)$(fish_comp_dir) assets/shell_completions/borgreport.fish
	@$(INSTALL_DATA) --verbose -D -t $(DESTDIR)$(zsh_comp_dir) assets/shell_completions/_borgreport
	@$(INSTALL_DATA) --verbose -D -t $(DESTDIR)$(sd_system_service_dir) assets/systemd/borgreport.service
	@$(INSTALL_DATA) --verbose -D -t $(DESTDIR)$(sd_system_service_dir) assets/systemd/borgreport.timer
	@$(INSTALL_DATA) --verbose -D -t $(DESTDIR)$(sd_user_service_dir) assets/systemd/borgreport.service
	@$(INSTALL_DATA) --verbose -D -t $(DESTDIR)$(sd_user_service_dir) assets/systemd/borgreport.timer

.PHONY: uninstall
uninstall:
	@rm --verbose --force $(DESTDIR)$(bindir)/borgreport
	@rm --verbose --force $(DESTDIR)$(man1dir)/borgreport.1
	@rm --verbose --force $(DESTDIR)$(bash_comp_dir)/borgreport.bash
	@rm --verbose --force $(DESTDIR)$(elv_comp_dir)/borgreport.elv
	@rm --verbose --force $(DESTDIR)$(fish_comp_dir)/borgreport.fish
	@rm --verbose --force $(DESTDIR)$(zsh_comp_dir)/_borgreport
	@rm --verbose --force $(DESTDIR)$(sd_system_service_dir)/borgreport.service
	@rm --verbose --force $(DESTDIR)$(sd_system_service_dir)/borgreport.timer
	@rm --verbose --force $(DESTDIR)$(sd_user_service_dir)/borgreport.service
	@rm --verbose --force $(DESTDIR)$(sd_user_service_dir)/borgreport.timer

.PHONY: clean
clean:
	$(CARGO) clean

# Upgrade all dependencies in cargo.toml
.PHONY: upgrade
upgrade:
	$(CARGO) update --recursive --verbose
	$(CARGO-UPGRADE) --recursive --verbose --verbose --incompatible

#### Development and Release Helper ####
# Note for assets:
# The non-PHONY asset targets do not directly depend on target/release/borgreport.
# The asset targets are supposed to be pre-generated and part of a release tarball.
#

# Collect all third-party licenses
LICENSE-THIRD-PARTY.md: about.hbs about.toml Cargo.lock
	$(CARGO-ABOUT) generate --locked --fail --threshold 1.0 $(addprefix --target ,$(native_target_triple) x86_64-unknown-linux-musl aarch64-unknown-linux-musl x86_64-apple-darwin aarch64-apple-darwin) --output-file $@ $<

# Checks on source files and dependencies
.PHONY: lint
lint:
	$(CARGO) check --locked --target $(native_target_triple)
	$(CARGO-CLIPPY) --locked --no-deps --target $(native_target_triple)
	$(CARGO-DENY) --locked check --hide-inclusion-graph
	$(CARGO-MSRV) verify --target $(native_target_triple)
	$(REUSE) lint -l

# Run the test suites
.PHONY: test test-all
test:
	$(CARGO) test --locked
test-all:
	$(CARGO) test --locked -- --include-ignored

# Update generated assets like man pages and shell_completions from last release build
.PHONY: assets
assets/man/borgreport.1: assets/man/borgreport.1.adoc Cargo.lock
	$(SED) -e 's!^// \(SPDX-.*\)!\.\\\" \1!w$@' -e 'd' $<
	$(ASCIIDOCTOR) --safe-mode secure --backend manpage --attribute release-version=$(version) --out-file - $< >> $@
assets/shell_completions/%: Cargo.lock src/cli.rs | target/release/borgreport
	@install --verbose --compare --mode=644 -D --target-directory=$(@D) target/release/assets/shell_completions/$*
assets: target/release/borgreport $(generated_assets) $(static_assets);

# Generate static binaries
# - Use LLVM LLD as the linker for better cross-plattform support
# - Enable LLD's Identical Code Folding for (slightly) smaller binaries
# - Remove local build paths from the binaries (trim-paths requires cargo >= 1.101)
# - MacOS requires to set SDKROOT in env or to have `xcrun` in PATH
.PHONY: static
target/%/static/borgreport:			static_build_args  = --config 'target.$*.linker = "$(LLD)"'
target/%/static/borgreport:			static_build_args += --config 'target.$*.rustflags = ["-C", "link-arg=--icf=all"]'
target/%/static/borgreport:			static_build_args += --config 'profile.static.trim-paths = "object"'
target/%-musl/static/borgreport:	static_build_args += --config 'target.$*.rustflags = ["-C", "target-feature=+crt-static"]'
target/%-musl/static/borgreport:	static_build_args += --config 'target.$*.rustflags = ["-C", "link-self-contained=yes"]'
target/%-darwin/static/borgreport:	static_build_args += --config 'env.MACOSX_DEPLOYMENT_TARGET = "11.0"'
target/%/static/borgreport: FORCE
	$(CARGO) build --profile static --locked --target $* $(static_build_args)
static: target/x86_64-unknown-linux-musl/static/borgreport \
		target/aarch64-unknown-linux-musl/static/borgreport \
		target/x86_64-apple-darwin/static/borgreport \
		target/aarch64-apple-darwin/static/borgreport;

# Compress static binaries with UPX
# this is experimental and not used for distribution
.PHONY: upx
target/%/upx/borgreport: target/%/static/borgreport
	@mkdir -p $(@D)
	$(UPX) --best --lzma -o $@ $<
upx: target/x86_64-unknown-linux-musl/upx/borgreport \
	 target/aarch64-unknown-linux-musl/upx/borgreport;

# Generate static Debian packages
.PHONY: deb
target/%/debian/borgreport_$(version)-1_amd64.deb: target/%/static/borgreport $(generated_assets) $(static_assets)
	$(CARGO-DEB) --no-build --no-strip --profile static --target $*
target/%/debian/borgreport_$(version)-1_arm64.deb: target/%/static/borgreport $(generated_assets) $(static_assets)
	$(CARGO-DEB) --no-build --no-strip --profile static --target $*
deb: target/x86_64-unknown-linux-musl/debian/borgreport_$(version)-1_amd64.deb \
	 target/aarch64-unknown-linux-musl/debian/borgreport_$(version)-1_arm64.deb;

# Generate static RPM packages
.PHONY: rpm
target/%/generate-rpm/borgreport-$(version)-1.x86_64.rpm: target/%/static/borgreport $(generated_assets) $(static_assets)
	$(CARGO-GENERATE-RPM) --profile static --payload-compress gzip --target $*
target/%/generate-rpm/borgreport-$(version)-1.aarch64.rpm: target/%/static/borgreport $(generated_assets) $(static_assets)
	$(CARGO-GENERATE-RPM) --profile static --payload-compress gzip --target $*
rpm: target/x86_64-unknown-linux-musl/generate-rpm/borgreport-$(version)-1.x86_64.rpm \
	 target/aarch64-unknown-linux-musl/generate-rpm/borgreport-$(version)-1.aarch64.rpm;

# Generate a source tarball
.PHONY: crate
target/package/borgreport-$(version).crate: FORCE $(generated_assets) $(static_assets)
	$(CARGO) package --locked --no-verify $(if $(ALLOW_DIRTY),--allow-dirty)
crate: target/package/borgreport-$(version).crate;

# Generate binary tarballs for static binaries
# https://www.gnu.org/software/tar/manual/html_node/Reproducibility.html
tar_create := GZIP=--best $(TAR) --create --auto-compress --sort=name --format=posix --pax-option='exthdr.name=%d/PaxHeaders/%f' --pax-option='delete=atime,delete=ctime' --mtime='1970-01-01T00:00:00Z' --numeric-owner --owner=0 --group=0 --mode='go+u,go-w'
tar_create_bin = $(tar_create) --file=$(abspath $@) --transform 's|^|borgreport-$(version)/|' --transform 's|/assets/|/|' $(generated_assets) $(static_assets) --directory=$(<D) $(<F)

# Collect all release artifacts in target/dist
.PHONY: dist
dist_artifacts := borgreport-$(version).tar.gz borgreport-$(version)-linux-x86_64.tar.gz borgreport-$(version)-linux-aarch64.tar.gz borgreport_$(version)-1_amd64.deb borgreport_$(version)-1_arm64.deb borgreport-$(version)-1.x86_64.rpm borgreport-$(version)-1.aarch64.rpm borgreport-$(version)-darwin-x86_64.tar.gz borgreport-$(version)-darwin-aarch64.tar.gz
target/dist/v$(version):
	@mkdir -p $@
# A crate file is a tar.gz: https://github.com/rust-lang/cargo/blob/master/src/cargo/ops/cargo_package.rs
target/dist/v$(version)/borgreport-$(version).tar.gz: target/package/borgreport-$(version).crate |target/dist/v$(version)
	@install --verbose --compare --mode=644 $< $@
target/dist/v$(version)/borgreport-$(version)-linux-x86_64.tar.gz:  target/x86_64-unknown-linux-musl/static/borgreport  $(generated_assets) $(static_assets) |target/dist/v$(version)
	$(tar_create_bin)
target/dist/v$(version)/borgreport-$(version)-linux-aarch64.tar.gz: target/aarch64-unknown-linux-musl/static/borgreport $(generated_assets) $(static_assets) |target/dist/v$(version)
	$(tar_create_bin)
target/dist/v$(version)/borgreport-$(version)-darwin-x86_64.tar.gz:  target/x86_64-apple-darwin/static/borgreport  $(generated_assets) $(static_assets) |target/dist/v$(version)
	$(tar_create_bin)
target/dist/v$(version)/borgreport-$(version)-darwin-aarch64.tar.gz: target/aarch64-apple-darwin/static/borgreport $(generated_assets) $(static_assets) |target/dist/v$(version)
	$(tar_create_bin)
target/dist/v$(version)/borgreport_$(version)-1_amd64.deb: target/x86_64-unknown-linux-musl/debian/borgreport_$(version)-1_amd64.deb  |target/dist/v$(version)
	@install --verbose --compare --mode=644 $< $@
target/dist/v$(version)/borgreport_$(version)-1_arm64.deb: target/aarch64-unknown-linux-musl/debian/borgreport_$(version)-1_arm64.deb |target/dist/v$(version)
	@install --verbose --compare --mode=644 $< $@
target/dist/v$(version)/borgreport-$(version)-1.x86_64.rpm:  target/x86_64-unknown-linux-musl/generate-rpm/borgreport-$(version)-1.x86_64.rpm   |target/dist/v$(version)
	@install --verbose --compare --mode=644 $< $@
target/dist/v$(version)/borgreport-$(version)-1.aarch64.rpm: target/aarch64-unknown-linux-musl/generate-rpm/borgreport-$(version)-1.aarch64.rpm |target/dist/v$(version)
	@install --verbose --compare --mode=644 $< $@
target/dist/v$(version)/SHA256SUMS: $(addprefix target/dist/v$(version)/, $(dist_artifacts))
	@env -C $(@D) -S sha256sum --binary $(notdir $^) > $@
dist: $(addprefix target/dist/v$(version)/, $(dist_artifacts) SHA256SUMS);

# Minisign all dist artifacts
# https://github.com/cargo-bins/cargo-binstall/blob/main/SIGNING.md
.PHONY: minisign
dist_artifacts_minisig :=  $(addsuffix .minisig,$(dist_artifacts))
$(addprefix target/dist/v$(version)/, $(dist_artifacts_minisig)) &: $(addprefix target/dist/v$(version)/, $(dist_artifacts) SHA256SUMS) |minisign/borgreport.key target/dist/v$(version)
	$(MINISIGN) -S -s minisign/borgreport.key -m $^
minisign: $(addprefix target/dist/v$(version)/, $(dist_artifacts_minisig));
