#!/bin/zsh
# Runs the UI oracle series while holding .local/client.lock once (the caller waits for it with flock):
#   1. the call census (wrapped), 2. every probe unwrapped at 1280x720, 3. the scaling and font probes at 1920x1080 and 1024x768,
#   4. the text probes with the Simplified Chinese interface (option language=CN).
# ONLY="name name" runs just those probes of the probes part. Usage: flock -x .local/client.lock zsh tests/oracle/ui/run_series.sh LABEL   (SKIP_CENSUS=1, SKIP_PROBES=1, SKIP_EXTRA=1 leave a part out)
# Results: .local/ui/<label>-<part>-<run>/ ; the census report is made by tests/oracle/ui/census_report.py and census_status.py.
cd "${0:A:h}/../../.." || exit 1
LABEL="${1:-series}"
D=tests/oracle/ui
echo "ui_oracle series $LABEL pid $$ since $(date -u +%FT%TZ)" > .local/client.lock
G=(python3 tools/oracle/resource_guard.py run --role ui --)
O=(python3 tools/oracle/ui_oracle.py --lock-held --accept-tos)
if [[ -z "$SKIP_CENSUS" ]]; then
	"${G[@]}" "${O[@]}" --label ${LABEL}-census --census --script $D/census_menu.lua --script $D/census_world.lua --seconds 900
fi
if [[ -z "$SKIP_PROBES" ]]; then
	SCRIPTS=()
	if [[ -z "$ONLY" ]]; then
		for f in $D/surface.lua $D/client_globals.lua $D/fps_baseline_menu.lua; do SCRIPTS+=(--script $f); done
	fi
	for f in $D/probes/*.lua; do
		[[ -n "$ONLY" && " $ONLY " != *" ${f:t:r} "* ]] && continue   # ONLY="A_x B_y": just these probes
		[[ ${f:t} == A_cursor_flags.lua ]] && continue          # it clears the pointer-visible flag: last of the menu probes
		if head -1 $f | grep -q "context: menu"; then SCRIPTS+=(--script $f); fi
	done
	[[ -f $D/probes/A_cursor_flags.lua && ( -z "$ONLY" || " $ONLY " == *" A_cursor_flags "* ) ]] && SCRIPTS+=(--script $D/probes/A_cursor_flags.lua)
	[[ -z "$ONLY" ]] && SCRIPTS+=(--script $D/fps_baseline_world.lua)
	for f in $D/probes/*.lua; do
		[[ -n "$ONLY" && " $ONLY " != *" ${f:t:r} "* ]] && continue
		if head -1 $f | grep -q "context: world"; then SCRIPTS+=(--script $f); fi
	done
	"${G[@]}" "${O[@]}" --label ${LABEL}-probes "${SCRIPTS[@]}" --seconds 1500
fi
if [[ -z "$SKIP_EXTRA" ]]; then
	SIZED=(B_scaling_getters B_font_metrics B_text_draw B_wrap_text B_scale_filter B_draw_offset B_ui_offscreen_10)
	for size in 1920x1080 1024x768; do
		SCRIPTS=()
		for n in $SIZED; do [[ -f $D/probes/$n.lua ]] && SCRIPTS+=(--script $D/probes/$n.lua); done
		"${G[@]}" "${O[@]}" --label ${LABEL}-size${size} --size $size "${SCRIPTS[@]}" --seconds 600
	done
	SCRIPTS=()
	for n in B_font_missing_glyph B_cn_glyphs B_l10n_ui B_text_draw B_font_metrics B_wrap_text; do [[ -f $D/probes/$n.lua ]] && SCRIPTS+=(--script $D/probes/$n.lua); done
	"${G[@]}" "${O[@]}" --label ${LABEL}-langCN --option language=CN "${SCRIPTS[@]}" --seconds 600
fi
: > .local/client.lock
