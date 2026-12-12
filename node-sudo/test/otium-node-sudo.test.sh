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
[ "\$1" = approvals ] && cat > "$CASE/applied-policy"
exit 0
STUB
	cat > "$CASE/bin/content" <<STUB
#!/bin/sh
echo called > "$CASE/content-called"
cat "$CASE/content-output" 2>/dev/null
STUB
	chmod +x "$CASE/bin/content" "$CASE/bin/openclaw"
	touch "$CASE/openclaw.mjs"
	echo '{ version: 1, defaults: { security: "allowlist", ask: "on-miss", askFallback: "deny" } }' > "$CASE/policy.json5"
}

run_wrapper() {
	PATH="$CASE/bin:$PATH" OTIUM_NODE_SUDO_POLICY="$CASE/policy.json5" OTIUM_NODE_SUDO_STATE="$CASE/state" OTIUM_NODE_SUDO_BUNDLE="$CASE/openclaw.mjs" \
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
# Reason: exactly these two calls, so the node never gets a config (e.g. tools.exec.mode auto) that would review again what the gateway already reviewed
check "pending code: applies the policy, then connects as phone sudo with the exec-only surface, and nothing else" \
	'[ "$(cat "$CASE/calls")" = "openclaw approvals set --stdin
openclaw connect https://gw.example.org/j/abc --display-name phone sudo --commands system.run,system.run.prepare,system.which,system.execApprovals.get,system.execApprovals.set" ] &&
	 cmp -s "$CASE/applied-policy" "$CASE/policy.json5"'

# arrange: no pending code
setup_case
echo 'Result: Bundle[{}]' > "$CASE/content-output"
# act
run_wrapper
# assert
check "no code: resumes the saved pairing without touching the policy" \
	'[ "$(cat "$CASE/calls")" = "openclaw node run" ]'

# arrange: pending code but no policy file
setup_case
echo 'Result: Bundle[{code=https://gw.example.org/j/abc}]' > "$CASE/content-output"
rm "$CASE/policy.json5"
# act
run_wrapper
# assert
check "no policy: refuses to pair (fail closed)" \
	'[ ! -e "$CASE/calls" ] && [ "$(cat "$CASE/rc")" != 0 ]'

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

# The shipped policy parses and holds the owner's approved values (node does JSON5 via openclaw; json5 isn't on the runner, so strip comments)
POLICY_JSON=$(sed 's#//.*##' "$HERE/../node-sudo-approvals.json5" | python3 -c "
import re,sys,json
t=sys.stdin.read()
t=re.sub(r'([{,]\s*)([A-Za-z_][A-Za-z0-9_]*)\s*:', r'\1\"\2\":', t)
t=re.sub(r',(\s*[}\]])', r'\1', t)
print(json.dumps(json.loads(t), sort_keys=True))")
check "shipped policy: allowlist + on-miss + deny fallback, only dumpsys and otium-settings allowlisted, by exact path" \
	'[ "$POLICY_JSON" = '"'"'{"agents": {"*": {"allowlist": [{"pattern": "/system/bin/dumpsys"}, {"pattern": "/system_ext/bin/otium-settings"}]}}, "defaults": {"ask": "on-miss", "askFallback": "deny", "autoAllowSkills": false, "security": "allowlist"}, "version": 1}'"'"' ]'

exit $FAILED
