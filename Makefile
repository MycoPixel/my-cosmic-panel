APP_ID := com.mycopixel.MyCosmicPanel
APP := my-cosmic-panel
VERSION := $(shell sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
CARGO ?= cargo
PREFIX ?= /usr
BINDIR ?= $(PREFIX)/bin
DATADIR ?= $(PREFIX)/share
DESTDIR ?=
RPMBUILD ?= rpmbuild

.PHONY: release build check test install install-applet uninstall uninstall-applet runtime-test dist rpm deb clean

release:
	$(CARGO) build --release

build: release

check:
	$(CARGO) check

test:
	$(CARGO) test
	desktop-file-validate resources/$(APP_ID).desktop
	desktop-file-validate resources/my-cosmic-panel.desktop
	appstreamcli validate --no-net resources/$(APP_ID).metainfo.xml

install: release
	install -Dm0755 target/release/$(APP) $(DESTDIR)$(BINDIR)/$(APP)
	# Remove the pre-0.2.2 default applet registration when upgrading.
	rm -f $(DESTDIR)$(DATADIR)/applications/$(APP_ID).desktop
	install -Dm0644 resources/my-cosmic-panel.desktop $(DESTDIR)$(DATADIR)/applications/my-cosmic-panel.desktop
	install -Dm0644 resources/$(APP_ID).metainfo.xml $(DESTDIR)$(DATADIR)/metainfo/$(APP_ID).metainfo.xml
	install -Dm0644 resources/icon.svg $(DESTDIR)$(DATADIR)/icons/hicolor/scalable/apps/$(APP_ID).svg
	@if [ -z "$(DESTDIR)" ] && command -v update-desktop-database >/dev/null 2>&1; then \
		update-desktop-database $(DATADIR)/applications; \
	fi
	@if [ -z "$(DESTDIR)" ] && command -v gtk-update-icon-cache >/dev/null 2>&1; then \
		gtk-update-icon-cache -q $(DATADIR)/icons/hicolor || true; \
	fi

# Optional COSMIC panel integration. The applet is only a launcher for the
# independent desktop runtime and is intentionally excluded from default install.
install-applet: install
	install -Dm0644 resources/$(APP_ID).desktop $(DESTDIR)$(DATADIR)/applications/$(APP_ID).desktop
	@if [ -z "$(DESTDIR)" ] && command -v update-desktop-database >/dev/null 2>&1; then \
		update-desktop-database $(DATADIR)/applications; \
	fi

uninstall-applet:
	rm -f $(DESTDIR)$(DATADIR)/applications/$(APP_ID).desktop

uninstall:
	rm -f $(DESTDIR)$(BINDIR)/$(APP)
	rm -f $(DESTDIR)$(DATADIR)/applications/my-cosmic-panel.desktop
	rm -f $(DESTDIR)$(DATADIR)/applications/$(APP_ID).desktop
	rm -f $(DESTDIR)$(DATADIR)/metainfo/$(APP_ID).metainfo.xml
	rm -f $(DESTDIR)$(DATADIR)/icons/hicolor/scalable/apps/$(APP_ID).svg
	@if [ -z "$(DESTDIR)" ] && command -v update-desktop-database >/dev/null 2>&1; then \
		update-desktop-database $(DATADIR)/applications; \
	fi
	@if [ -z "$(DESTDIR)" ] && command -v gtk-update-icon-cache >/dev/null 2>&1; then \
		gtk-update-icon-cache -q $(DATADIR)/icons/hicolor || true; \
	fi

runtime-test: release
	MY_COSMIC_PANEL_BIN=$(CURDIR)/target/release/$(APP) ./scripts/runtime-test.sh

dist:
	mkdir -p dist
	rm -f dist/$(APP)-$(VERSION).tar.gz
	tar --sort=name --mtime='UTC 2024-01-01' --owner=0 --group=0 --numeric-owner \
		--exclude='.git' --exclude='target' --exclude='dist' \
		--transform='s,^,$(APP)-$(VERSION)/,' \
		-czf dist/$(APP)-$(VERSION).tar.gz \
		Cargo.toml $(wildcard Cargo.lock) README.md LICENSE CONTRIBUTING.md Makefile \
		resources src packaging scripts

rpm: dist
	mkdir -p dist/rpmbuild/BUILD dist/rpmbuild/BUILDROOT dist/rpmbuild/RPMS \
		dist/rpmbuild/SOURCES dist/rpmbuild/SPECS dist/rpmbuild/SRPMS
	cp dist/$(APP)-$(VERSION).tar.gz dist/rpmbuild/SOURCES/
	$(RPMBUILD) -bb --define "_topdir $(CURDIR)/dist/rpmbuild" packaging/$(APP).spec

deb: release
	./scripts/build-deb.sh

clean:
	$(CARGO) clean
	rm -rf dist
