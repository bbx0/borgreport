# SPDX-FileCopyrightText: 2024 Philipp Micheel <bbx0+borgreport@bitdevs.de>
# SPDX-License-Identifier: GPL-3.0-or-later

# Install borgreport from a binary archive (Linux)
#
# Usage:
#	sudo make install
#	sudo make uninstall

SHELL	= /bin/sh

# Install commands
INSTALL			= install
INSTALL_PROGRAM	= $(INSTALL)
INSTALL_DATA	= $(INSTALL) --mode=644

# Common prefix for installation directories
PREFIX		= /usr/local
prefix		= $(PREFIX)
exec_prefix	= $(prefix)
bindir		= $(exec_prefix)/bin
datarootdir	= $(prefix)/share
datadir		= $(datarootdir)
mandir		= $(datarootdir)/man
man1dir		= $(mandir)/man1

# Shell completion directories
bash_comp_dir	= $(datadir)/bash-completion/completions
elv_comp_dir	= $(datadir)/elvish/lib
fish_comp_dir	= $(datadir)/fish/vendor_completions.d
zsh_comp_dir	= $(datadir)/zsh/site-functions

# Systemd directories
sd_system_dir	= $(prefix)/lib/systemd/system
sd_user_dir		= $(prefix)/lib/systemd/user

units	= borgreport.service borgreport.timer

.PHONY: help install uninstall
help:
	@echo "Run 'sudo make install' or 'sudo make uninstall'"

install:
	@$(INSTALL_PROGRAM) --verbose -D --target-directory=$(DESTDIR)$(bindir) borgreport
	@$(INSTALL_DATA) --verbose -D --target-directory=$(DESTDIR)$(man1dir) man/borgreport.1
	@$(INSTALL_DATA) --verbose -D --target-directory=$(DESTDIR)$(bash_comp_dir) shell_completions/borgreport.bash
	@$(INSTALL_DATA) --verbose -D --target-directory=$(DESTDIR)$(elv_comp_dir) shell_completions/borgreport.elv
	@$(INSTALL_DATA) --verbose -D --target-directory=$(DESTDIR)$(fish_comp_dir) shell_completions/borgreport.fish
	@$(INSTALL_DATA) --verbose -D --target-directory=$(DESTDIR)$(zsh_comp_dir) shell_completions/_borgreport
	@$(INSTALL_DATA) --verbose -D --target-directory=$(DESTDIR)$(sd_system_dir) $(addprefix systemd/,$(units))
	@$(INSTALL_DATA) --verbose -D --target-directory=$(DESTDIR)$(sd_user_dir) $(addprefix systemd/,$(units))

uninstall:
	@rm --verbose --force $(DESTDIR)$(bindir)/borgreport
	@rm --verbose --force $(DESTDIR)$(man1dir)/borgreport.1
	@rm --verbose --force $(DESTDIR)$(bash_comp_dir)/borgreport.bash
	@rm --verbose --force $(DESTDIR)$(elv_comp_dir)/borgreport.elv
	@rm --verbose --force $(DESTDIR)$(fish_comp_dir)/borgreport.fish
	@rm --verbose --force $(DESTDIR)$(zsh_comp_dir)/_borgreport
	@rm --verbose --force $(addprefix $(DESTDIR)$(sd_system_dir)/,$(units))
	@rm --verbose --force $(addprefix $(DESTDIR)$(sd_user_dir)/,$(units))
