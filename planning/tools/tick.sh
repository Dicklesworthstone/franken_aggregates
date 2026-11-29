#!/usr/bin/env bash
# One-screen tick for the franken_aggregates--brenner NTM session (read-only).
S=franken_aggregates--brenner
W=/Users/jemanuel/projects/franken_aggregates
date -u +%H:%MZ
for i in $(command tmux list-panes -t "$S" -F '#{pane_index}'); do
  title=$(command tmux display-message -p -t "$S:0.$i" '#{pane_title}' | sed 's/.*__//')
  cmd=$(command tmux display-message -p -t "$S:0.$i" '#{pane_current_command}')
  buf=$(command tmux capture-pane -p -t "$S:0.$i" -S -60)
  done_line=$(printf '%s\n' "$buf" | grep -E '^\s*(•\s*)?(DONE|PASS|PART|REVIEW|INTEGRATE) ' | tail -1 | cut -c1-120)
  state=$(printf '%s\n' "$buf" | grep -oE 'Working \([^)]*\)|weekly [0-9]+% left|Context [0-9]+% left|esc to cancel|limit|rate' | sort -u | tr '\n' ' ')
  printf '%s %-6s %-7s %s | %s\n' "$i" "$title" "$cmd" "$state" "$done_line"
done
echo "--- files"
ls -la "$W"/planning/brenner/analyses/ "$W"/.mor/run-20261128T193000Z/raw/ "$W"/planning/mor_case_parts/ "$W"/planning/idea_wizard/ "$W"/planning/plan_parts/ 2>/dev/null | grep -E '\.md$' | awk '{print $5, $NF}'
