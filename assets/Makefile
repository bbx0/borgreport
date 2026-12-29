# SPDX-FileCopyrightText: 2024 Philipp Micheel <bbx0+borgreport@bitdevs.de>
# SPDX-License-Identifier: GPL-3.0-or-later

# Install borgreport from a binary archive (Linux, macOS)
#
# Usage:
#	sudo make install
#	sudo make uninstall

SHELL	= /bin/sh

# Install commands
INSTALL			= install
INSTALL_PROGRAM	= $(INSTALL)
INSTALL_DATA	= $(INSTALL) -m 644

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
fish_comp_dir	= $(datadir)/fish/vendor_completions.d
zsh_comp_dir	= $(datadir)/zsh/site-functions

# Systemd directories
sd_system_dir	= $(prefix)/lib/systemd/system
sd_user_dir		= $(prefix)/lib/systemd/user

# No systemd on macOS
ifneq ($(shell uname -s),Darwin)
units	= borgreport.service borgreport.timer
endif

.PHONY: help install uninstall
help:
	@echo "Run 'sudo make install' or 'sudo make uninstall'"

install:
	@mkdir -p $(DESTDIR)$(bindir)
	@$(INSTALL_PROGRAM) -v borgreport $(DESTDIR)$(bindir)
	@mkdir -p $(DESTDIR)$(man1dir)
	@$(INSTALL_DATA) -v man/borgreport.1 $(DESTDIR)$(man1dir)
	@mkdir -p $(DESTDIR)$(bash_comp_dir)
	@$(INSTALL_DATA) -v shell_completions/borgreport.bash $(DESTDIR)$(bash_comp_dir)
	@mkdir -p $(DESTDIR)$(fish_comp_dir)
	@$(INSTALL_DATA) -v shell_completions/borgreport.fish $(DESTDIR)$(fish_comp_dir)
	@mkdir -p $(DESTDIR)$(zsh_comp_dir)
	@$(INSTALL_DATA) -v shell_completions/_borgreport $(DESTDIR)$(zsh_comp_dir)
ifneq ($(units),)
	@mkdir -p $(DESTDIR)$(sd_system_dir)
	@$(INSTALL_DATA) -v $(addprefix systemd/,$(units)) $(DESTDIR)$(sd_system_dir)
	@mkdir -p $(DESTDIR)$(sd_user_dir)
	@$(INSTALL_DATA) -v $(addprefix systemd/,$(units)) $(DESTDIR)$(sd_user_dir)
endif

uninstall:
	@rm -fv $(DESTDIR)$(bindir)/borgreport
	@rm -fv $(DESTDIR)$(man1dir)/borgreport.1
	@rm -fv $(DESTDIR)$(bash_comp_dir)/borgreport.bash
	@rm -fv $(DESTDIR)$(fish_comp_dir)/borgreport.fish
	@rm -fv $(DESTDIR)$(zsh_comp_dir)/_borgreport
ifneq ($(units),)
	@rm -fv $(addprefix $(DESTDIR)$(sd_system_dir)/,$(units))
	@rm -fv $(addprefix $(DESTDIR)$(sd_user_dir)/,$(units))
endif
