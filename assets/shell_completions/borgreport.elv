
use builtin;
use str;

set edit:completion:arg-completer[borgreport] = {|@words|
    fn spaces {|n|
        builtin:repeat $n ' ' | str:join ''
    }
    fn cand {|text desc|
        edit:complex-candidate $text &display=$text' '(spaces (- 14 (wcswidth $text)))$desc
    }
    var command = 'borgreport'
    for word $words[1..-1] {
        if (str:has-prefix $word '-') {
            break
        }
        set command = $command';'$word
    }
    var completions = [
        &'borgreport'= {
            cand --env-dir 'Read repositories from the *.env files in <PATH>'
            cand --env-inherit 'Read one repository from the current BORG_* variables and name it <REPOSITORY>'
            cand --text-to 'Write the text report to <FILE> (- for stdout)'
            cand --html-to 'Write the HTML report to <FILE>'
            cand --metrics-to 'Write OpenMetrics to <FILE>'
            cand --mail-to 'Send the report to <ADDR> via `sendmail`'
            cand --mail-from 'Send the report from <ADDR> (default: user@host)'
            cand --glob-archives 'Only report archives matching <GLOB>, e.g. "etc-* srv-*"'
            cand --check 'Run `borg check`'
            cand --check-options 'Pass <OPTS> to `borg check`'
            cand --compact 'Run `borg compact`'
            cand --compact-options 'Pass <OPTS> to `borg compact`'
            cand --borg-binary 'Use the `borg` binary at <FILE>'
            cand --max-age-hours 'Warn when the last backup is older than <HOURS> (default: 24)'
            cand --no-progress 'Hide progress updates'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
            cand -V 'Print version'
            cand --version 'Print version'
        }
    ]
    $completions[$command]
}
