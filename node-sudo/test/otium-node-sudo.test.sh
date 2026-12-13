#!/bin/sh
# Runs the wrapper against stub `content` and `openclaw` on PATH; each case asserts what got invoked.
set -eu
HERE=$(cd "$(dirname "$0")" && pwd)
WRAPPER="$HERE/../otium-node-sudo"
FAILED=0

setup_case() {
	CASE=$(mktemp -d)
	mkdir -p "$CASE/bin"
	cat > "$CASE/bin/openclaw" <<STUB
#!/bin/sh
echo "openclaw \$*" >> "$CASE/calls"
exit 0
STUB
	cat > "$CASE/bin/content" <<STUB
#!/bin/sh
echo called > "$CASE/content-called"
cat "$CASE/content-output" 2>/dev/null
STUB
	chmod +x "$CASE/bin/content" "$CASE/bin/openclaw"
	touch "$CASE/openclaw.mjs"
}

run_wrapper() {
	PATH="$CASE/bin:$PATH" OTIUM_NODE_SUDO_STATE="$CASE/state" OTIUM_NODE_SUDO_BUNDLE="$CASE/openclaw.mjs" \
		OTIUM_NODE_SUDO_RETRY_SECONDS=0 sh "$WRAPPER" > "$CASE/out" 2>&1 && echo 0 > "$CASE/rc" || echo $? > "$CASE/rc"
}

check() { # name, condition
	if eval "$2"; then echo "ok   $1"; else echo "FAIL $1"; cat "$CASE/calls" "$CASE/out" 2>/dev/null || true; FAILED=1; fi
}

# arrange: setup holds a pending code
setup_case
echo 'Result: Bundle[{code=https://gw.example.org/j/abc}]' > "$CASE/content-output"
# act
run_wrapper
# assert
# Reason: exactly one call, so the node keeps OpenClaw's shipped exec defaults (no approvals file, no allowlist, no review)
check "pending code: connects as phone sudo with the exec-only surface, and nothing else" \
	'[ "$(cat "$CASE/calls")" = "openclaw connect https://gw.example.org/j/abc --display-name phone sudo --commands system.run,system.run.prepare,system.which,system.execApprovals.get,system.execApprovals.set" ]'

# arrange: no pending code
setup_case
echo 'Result: Bundle[{}]' > "$CASE/content-output"
# act
run_wrapper
# assert
check "no code: resumes the saved pairing" \
	'[ "$(cat "$CASE/calls")" = "openclaw node run" ]'

# arrange: pending code but no openclaw bundle installed yet
setup_case
echo 'Result: Bundle[{code=https://gw.example.org/j/abc}]' > "$CASE/content-output"
rm "$CASE/openclaw.mjs"
# act
run_wrapper
# assert
# Reason: the code is single-use, so it must stay with setup until a bundle can redeem it
check "no bundle: fails without taking the code or calling openclaw" \
	'[ ! -e "$CASE/calls" ] && [ ! -e "$CASE/content-called" ] && [ "$(cat "$CASE/rc")" != 0 ]'

exit $FAILED
