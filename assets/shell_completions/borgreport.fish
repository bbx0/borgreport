complete -c borgreport -l env-dir -d 'Read repositories from the *.env files in <PATH>' -r -f -a "(__fish_complete_directories)"
complete -c borgreport -l env-inherit -d 'Read one repository from the current BORG_* variables and name it <REPOSITORY>' -r -f
complete -c borgreport -l text-to -d 'Write the text report to <FILE> (- for stdout)' -r -F
complete -c borgreport -l html-to -d 'Write the HTML report to <FILE>' -r -F
complete -c borgreport -l metrics-to -d 'Write OpenMetrics to <FILE>' -r -F
complete -c borgreport -l mail-to -d 'Send the report to <ADDR> via `sendmail`' -r -f
complete -c borgreport -l mail-from -d 'Send the report from <ADDR> (default: user@host)' -r -f
complete -c borgreport -l glob-archives -d 'Only report archives matching <GLOB>, e.g. "etc-* srv-*"' -r -f
complete -c borgreport -l check -d 'Run `borg check`' -r -f -a "true\t''
false\t''"
complete -c borgreport -l check-options -d 'Pass <OPTS> to `borg check`' -r -f
complete -c borgreport -l compact -d 'Run `borg compact`' -r -f -a "true\t''
false\t''"
complete -c borgreport -l compact-options -d 'Pass <OPTS> to `borg compact`' -r -f
complete -c borgreport -l borg-binary -d 'Use the `borg` binary at <FILE>' -r -F
complete -c borgreport -l max-age-hours -d 'Warn when the last backup is older than <HOURS> (default: 24)' -r -f
complete -c borgreport -l no-progress -d 'Hide progress updates'
complete -c borgreport -s h -l help -d 'Print help (see more with \'--help\')'
complete -c borgreport -s V -l version -d 'Print version'
