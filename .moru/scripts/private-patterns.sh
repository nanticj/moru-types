# shellcheck shell=bash disable=SC2034  # the patterns are read by check-private.sh, which sources this file
# The built-in patterns of check-private.sh (.moru/scripts/check-private.sh,
# header), and the reader of the machine's private terms.

# A pattern must not match its own text here: these files are scanned too.
# Token formats are case-sensitive, so ordinary words do not match them.
token_patterns=(
  # `( BLOCK)?`: an armored PGP secret key.
  '-----BEGIN ([A-Z0-9]+ )*PRIVATE KEY( BLOCK)?-----'
  'gh[pousr]_[A-Za-z0-9]{36}'
  'github_pat_[A-Za-z0-9_]{40,}'
  '(AKIA|ASIA)[0-9A-Z]{16}'
  'AIza[0-9A-Za-z_-]{35}'
  'xox[abprs]-[A-Za-z0-9-]{10,}'
  '(^|[^A-Za-z0-9_-])sk-(ant-)?[A-Za-z0-9_-]{20,}'
  '(^|[^A-Za-z0-9])cio[A-Za-z0-9]{30,}'
  # A home path anywhere, as written (`api.github.com/users/x/` is a URL).
  '/(home|Users)/[A-Za-z_][A-Za-z0-9._-]*/'
  # A macOS home at a word start; lowercase `/users/` is a web route.
  '(^|[^[:alnum:]._~-])/Users/[A-Za-z_]'
  # A Korean resident or alien registration number: YYMMDD, a hyphen or en
  # dash, then seven digits starting with 1-8; not inside a longer number or
  # a hex hash. The separator is required: without it, 13-digit millisecond
  # timestamps match, and a space joins unrelated numbers in data.
  '(^|[^[:alnum:]])[0-9]{2}(0[1-9]|1[0-2])(0[1-9]|[12][0-9]|3[01])(-|–)[1-8][0-9]{6}($|[^[:alnum:]])'
)
# Matched in any case (Windows paths and host names are case-insensitive),
# as are the private terms: a Linux home at a word start; a Windows home
# (`C:`, or WSL's `/mnt/c`); a home written with backslashes (Windows, WSL's
# `\\wsl$\<distro>\home\<user>`, escaped); a JSON-escaped or URL-encoded
# home; a session link, plain, JSON-escaped or URL-encoded.
path_patterns=(
  '(^|[^[:alnum:]._~-])/home/[A-Za-z_]'
  '([A-Za-z]:|/mnt/[a-z])/Users/[A-Za-z_]'
  '\\+(home|Users)\\+[A-Za-z_]'
  '\\/(home|Users)\\/[A-Za-z_]'
  '%2F(home|Users)%2F[A-Za-z_]'
  'claude\.ai/code/session_'
  'claude\.ai\\/code\\/session_'
  'claude\.ai%2Fcode%2Fsession_'
)
# Matched with `grep -P`: the extended-regex engine is quadratic on a long
# line (minified or data files) and would stall a commit.
# The @ may be URL-encoded (a link that carries an address) or JSON-escaped.
email_re='[A-Za-z0-9._%+-]+(?:@|%40|\\u0040)[A-Za-z0-9.-]+\.[A-Za-z]{2,}'
# Addresses that are meant to be public, reserved names (RFC 2606) and an
# image's scale suffix (`icon@2x.png`).
email_allow='(@users\.noreply\.github\.com|^noreply@github\.com|^noreply@anthropic\.com|@([a-z0-9-]+\.)*example\.(com|org|net)|\.(test|example|invalid|localhost)|^git@github\.com|@[1-9]x\.(png|jpe?g|gif|webp|svg|avif))$'

# read_private_terms <file>: the terms of private-terms.txt into the array
# `private_terms`; a file that cannot be read, a term with a comment after
# it or an invalid regex stops the check (exit 2).
read_private_terms() {
  local t
  if [[ ! -f "$1" || ! -r "$1" ]]; then
    echo "check-private: cannot read $1 as a file; fix it." >&2
    exit 2
  fi
  # A UTF-8 byte-order mark, a CR (edited from Windows) or a space left at
  # either end would become part of the regex, which then never matches
  # (a space a term needs is written `[ ]`). Real bytes ($'…'): GNU sed under
  # POSIXLY_CORRECT reads \x in a script literally.
  mapfile -t private_terms < <(sed -E $'1s/^\xef\xbb\xbf//; s/^[[:space:]]+//; s/[[:space:]]+$//' "$1" \
    | grep -vE '^(#|$)')
  for t in "${private_terms[@]}"; do
    # A `# reason` after a term (as moru.conf allows) would become part of
    # the regex, which then never matches.
    if [[ "$t" =~ [[:space:]]# ]]; then
      echo "check-private: the term '$t' in $1 holds ' #': a comment takes a line of its own; a literal '#' after a space is written '[ ]#'" >&2
      exit 2
    fi
    # Matched per character, as the scan matches it.
    LC_ALL=C.UTF-8 grep -qE -e "$t" </dev/null
    if (($? == 2)); then
      echo "check-private: invalid extended regex '$t' in $1" >&2
      exit 2
    fi
  done
}
