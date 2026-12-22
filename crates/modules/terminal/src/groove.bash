__groove_mark() { printf '\033]133;%s\007' "$1"; }
__groove_ran=0
__groove_ready=0
__groove_send=0
__groove_before() {
  [ "$__groove_ready" = 1 ] || return 0
  case "$BASH_COMMAND" in
    __groove_code=*) __groove_ready=0; return 0 ;;
    __groove_enter) return 0 ;;
  esac
  __groove_ready=0
  __groove_ran=1
  if [ "$__groove_send" = 1 ]; then printf '\033]633;GrooveSend\007'; fi
  __groove_send=0
  __groove_mark C
}
__groove_after() {
  if [ "$__groove_ran" = 1 ]; then __groove_mark "D;$__groove_code"; fi
  __groove_ran=0
  __groove_send=0
  printf '\033]7;file://%s%s\007' "${HOSTNAME:-}" "$PWD"
  printf '\033]633;P;Kubeconfig=%s\007' "${KUBECONFIG:-}"
  printf '\033]633;P;Branch=%s\007' "$(git symbolic-ref --short -q HEAD 2>/dev/null || git rev-parse --short HEAD 2>/dev/null)"
  PS1='\[\033]133;A\007\033[32m\]$\[\033[0m\] \[\033]133;B\007\]'
  __groove_ready=1
}
__groove_enter() {
  case "$READLINE_LINE" in
    '>>'*)
      READLINE_LINE="${READLINE_LINE#>>}"
      READLINE_LINE="${READLINE_LINE#"${READLINE_LINE%%[![:space:]]*}"}"
      READLINE_POINT=${#READLINE_LINE}
      __groove_send=1
      ;;
  esac
}
for __groove_map in emacs vi-insert vi-command; do
  bind -m "$__groove_map" -x '"\C-x\C-g": __groove_enter'
  bind -m "$__groove_map" '"\C-x\C-a": accept-line'
  bind -m "$__groove_map" '"\C-m": "\C-x\C-g\C-x\C-a"'
  bind -m "$__groove_map" '"\C-j": "\C-x\C-g\C-x\C-a"'
done
unset __groove_map
trap '__groove_before' DEBUG
PROMPT_COMMAND="__groove_code=\$?${PROMPT_COMMAND:+;$PROMPT_COMMAND};__groove_after"
