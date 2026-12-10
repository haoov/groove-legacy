export PAGER=cat GIT_PAGER=cat MANPAGER=cat SYSTEMD_PAGER=cat GH_PAGER=cat AWS_PAGER=
export EDITOR=false VISUAL=false GIT_EDITOR=false KUBE_EDITOR=false
__groove_mark() { printf '\033]133;%s\007' "$1"; }
__groove_ran=0
__groove_ready=0
__groove_before() {
  [ "$__groove_ready" = 1 ] || return 0
  case "$BASH_COMMAND" in __groove_code=*) __groove_ready=0; return 0 ;; esac
  __groove_ready=0
  __groove_ran=1
  __groove_mark C
}
__groove_after() {
  if [ "$__groove_ran" = 1 ]; then __groove_mark "D;$__groove_code"; fi
  __groove_ran=0
  printf '\033]7;file://%s%s\007' "${HOSTNAME:-}" "$PWD"
  printf '\033]633;P;Kubeconfig=%s\007' "${KUBECONFIG:-}"
  case "$PS1" in
    *'133;A'*) ;;
    *) PS1="\[\033]133;A\007\]${PS1}\[\033]133;B\007\]" ;;
  esac
  __groove_ready=1
}
trap '__groove_before' DEBUG
PROMPT_COMMAND="__groove_code=\$?${PROMPT_COMMAND:+;$PROMPT_COMMAND};__groove_after"
