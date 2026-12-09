#!/usr/bin/env bash
# Écrit en Markdown la note d'une release, pour l'utilisateur : nouveautés,
# corrections et performances décrites par la « Note de version » de chaque PR,
# instructions d'installation, lien de comparaison.
#
# Pour chaque commit de la release (sujet Conventional Commits, `(#N)` = PR
# fusionnée en squash), la description de la PR est lue par l'API GitHub :
# - section `## Note de version` : une entrée par ligne ; à défaut, le sujet du commit ;
# - note « Aucune », ou type autre que feat/fix/perf (chore, ci, docs, refactor…) :
#   changement technique, non détaillé (seulement compté), sauf s'il ferme une issue
#   (`Closes|Fixes|Resolves #N` dans la PR ou le commit) ;
# - toute entrée liée à une issue en donne le lien et le titre.
# Une PR ou une issue illisible (API, jeton) n'arrête rien : le sujet du commit sert.
# Les textes des PR et des issues ne sont pas de confiance : `@nom` est mis en code
# pour ne notifier personne, et rien n'est évalué.
#
# Usage : release-notes.sh <version> <commit> [<tag précédent>]
# Variables : GITHUB_SERVER_URL, GITHUB_REPOSITORY (liens et API), GH_TOKEN (gh api).
set -euo pipefail

if (($# < 2 || $# > 3)); then
	echo "Usage : $(basename "$0") <version> <commit> [<tag précédent>]" >&2
	exit 2
fi
version="$1"
target="$2"
previous_tag="${3:-}"

server="${GITHUB_SERVER_URL:-https://github.com}"
repository="${GITHUB_REPOSITORY:-Bergamof/hubergamof}"
repo_url="$server/$repository"
readonly SUBJECT_PATTERN='^([a-z]+)(\([^)]*\))?(!)?: (.*)$'
readonly PULL_REQUEST_PATTERN=' \(#([0-9]+)\)$'
readonly NO_NOTE_PATTERN='^(aucune?|néant)\.?$'
readonly CLOSING_PATTERN='\b(close[sd]?|fix(e[sd])?|resolve[sd]?)[[:space:]]*:?[[:space:]]+#[0-9]+'

range="$target"
[[ -z "$previous_tag" ]] || range="$previous_tag..$target"

breaking=() features=() fixes=() performance=() technical=()
hidden_count=0

# `@nom` mis en code : un texte de PR ou d'issue ne notifie personne.
# shellcheck disable=SC2016  # les backticks sont du Markdown littéral
quiet_mentions() {
	sed -E 's/(^|[^`[:alnum:]])@([A-Za-z0-9_-]+)/\1`@\2`/g' <<<"$1"
}

github_api() { # github_api <chemin sous le dépôt> <filtre jq>
	gh api "repos/$repository/$1" --jq "$2" 2>/dev/null
}

# Commentaires HTML retirés (consignes du modèle de PR : ni note, ni issue
# fermée), retours chariot aussi (descriptions écrites sous Windows).
strip_comments() {
	tr -d '\r' | awk '
		{
			rest = $0
			kept = ""
			while (rest != "") {
				if (in_comment) {
					end = index(rest, "-->")
					if (!end) break
					rest = substr(rest, end + 3)
					in_comment = 0
				} else {
					start = index(rest, "<!--")
					if (!start) { kept = kept rest; break }
					kept = kept substr(rest, 1, start - 1)
					rest = substr(rest, start + 4)
					in_comment = 1
				}
			}
			print kept
		}
	'
}

# Lignes de la section « Note de version » d'une description de PR sans
# commentaires (entrée standard) : puces retirées, section close au titre
# suivant, à un trait horizontal ou à une ligne `Closes #N` ; espaces resserrés
# (place d'un commentaire retiré).
extract_note() {
	awk '
		/^#+[[:space:]]/ { in_note = ($0 ~ /^##+[[:space:]]+Note de version[[:space:]]*$/); next }
		/^[[:space:]]*(-{3,}|\*{3,}|_{3,})[[:space:]]*$/ { in_note = 0; next }
		!in_note { next }
		tolower($0) ~ /^[[:space:]]*(close[sd]?|fix(e[sd])?|resolve[sd]?)[[:space:]]*:?[[:space:]]+#[0-9]+[[:space:]]*$/ { next }
		{
			sub(/^[[:space:]]*[-*][[:space:]]+/, "")
			sub(/^[[:space:]]+/, "")
			sub(/[[:space:]]+$/, "")
			gsub(/[[:space:]][[:space:]]+/, " ")
			if ($0 != "") print
		}
	'
}

closed_issues() { # closed_issues <texte> : numéros des issues fermées, sans doublon
	grep -oiE "$CLOSING_PATTERN" <<<"$1" | grep -oE '[0-9]+$' | sort -un || true
}

# « (issue [#N](…) : titre) » pour chaque issue fermée ; une PR citée par erreur
# (« Fixes #12 » vers une PR) est ignorée, une issue illisible garde son lien seul.
issue_suffix() { # issue_suffix <texte>
	local number title references=()
	while IFS= read -r number; do
		[[ -n "$number" ]] || continue
		# Titre vide : c'est une PR (une issue a toujours un titre).
		if title="$(github_api "issues/$number" 'if .pull_request then "" else .title end')"; then
			[[ -n "$title" ]] || continue
			references+=("issue [#$number]($repo_url/issues/$number) : $(quiet_mentions "$title")")
		else
			echo "Avertissement : issue #$number illisible, lien sans titre." >&2
			references+=("issue [#$number]($repo_url/issues/$number)")
		fi
	done < <(closed_issues "$1")
	((${#references[@]} > 0)) || return 0
	local joined
	joined="$(printf ' ; %s' "${references[@]}")"
	printf ' (%s)' "${joined# ; }"
}

pull_request_body() { # pull_request_body <sujet>
	local number
	[[ "$1" =~ $PULL_REQUEST_PATTERN ]] || return 0
	number="${BASH_REMATCH[1]}"
	github_api "pulls/$number" '.body // ""' ||
		echo "Avertissement : PR #$number illisible, sujet du commit utilisé." >&2
}

add_entries() { # add_entries <tableau> <suffixe> <lignes…> : suffixe sur la première
	local -n entries="$1"
	local suffix="$2" line
	shift 2
	entries+=("$(quiet_mentions "$1")$suffix")
	shift
	for line in "$@"; do
		entries+=("$(quiet_mentions "$line")")
	done
}

classify() {
	local commit="$1" subject body pr_body description type="" target="" suffix
	local note=()
	subject="$(git log -1 --format=%s "$commit")"
	body="$(git log -1 --format=%b "$commit")"
	pr_body="$(pull_request_body "$subject" | strip_comments)"
	mapfile -t note < <(extract_note <<<"$pr_body")
	description="${subject% (#*)}"

	if [[ "$subject" =~ $SUBJECT_PATTERN ]]; then
		type="${BASH_REMATCH[1]}"
		description="${BASH_REMATCH[4]}"
		description="${description% (#*)}"
		if [[ -n "${BASH_REMATCH[3]}" ]] || grep -qE '^BREAKING[ -]CHANGE:' <<<"$body"; then
			target=breaking
		else
			case "$type" in
			feat) target=features ;;
			fix) target=fixes ;;
			perf) target=performance ;;
			esac
		fi
	fi
	description="${description^}"
	if ((${#note[@]} == 1)) && [[ "${note[0],,}" =~ $NO_NOTE_PATTERN ]]; then
		[[ "$target" == breaking ]] || target=""
		note=()
	fi

	suffix="$(issue_suffix "$pr_body"$'\n'"$body")"
	((${#note[@]} > 0)) || note=("$description")
	if [[ -n "$target" ]]; then
		add_entries "$target" "$suffix" "${note[@]}"
	elif [[ -n "$suffix" ]]; then
		add_entries technical "$suffix" "$description"
	else
		hidden_count=$((hidden_count + 1))
	fi
}

print_section() { # print_section <titre> <entrées…>
	local title="$1"
	shift
	(($# > 0)) || return 0
	printf '### %s\n\n' "$title"
	printf -- '- %s\n' "$@"
	printf '\n'
}

print_hidden_count() {
	((hidden_count > 0)) || return 0
	local plural=""
	((hidden_count == 1)) || plural="s"
	printf 'Et %d changement%s technique%s (dépendances, intégration continue, outillage)' \
		"$hidden_count" "$plural" "$plural"
	if [[ -n "$previous_tag" ]]; then
		printf ' : voir la comparaison complète ci-dessous.\n\n'
	else
		printf '.\n\n'
	fi
}

while IFS= read -r commit; do
	classify "$commit"
done < <(git rev-list --reverse "$range")

printf '## HuBergamof %s\n\n' "$version"
print_section "Changements incompatibles" "${breaking[@]}"
print_section "Nouveautés" "${features[@]}"
print_section "Corrections" "${fixes[@]}"
print_section "Performances" "${performance[@]}"
print_section "Changements techniques liés à une issue" "${technical[@]}"
print_hidden_count

cat <<INSTALL
### Installation

Ubuntu 24.04 ou plus, Debian 12 ou plus :

\`\`\`bash
sudo apt install ./hubergamof_${version}_amd64.deb
\`\`\`

Manjaro, Arch Linux :

\`\`\`bash
sudo pacman -U hubergamof-${version}-1-x86_64.pkg.tar.zst
\`\`\`

Le paquet installe la règle udev, active le service utilisateur et le démarre
dans les sessions graphiques ouvertes. Docker (module Docker) est une dépendance
optionnelle : l'utilisateur doit appartenir au groupe \`docker\`. Les sommes
SHA-256 des fichiers sont dans \`SHA256SUMS\`.

INSTALL

if [[ -n "$previous_tag" ]]; then
	printf '**Comparaison complète** : %s/compare/%s...v%s\n' "$repo_url" "$previous_tag" "$version"
fi
