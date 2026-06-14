# prolog-format.kak - Kakoune integration for the `prolog-fmt` formatter
#
# Opt into one of the two modules from your kakrc:
#
#   require-module prolog-fmt
#       Sets `formatcmd` on every Prolog buffer, so `:format` (alias for
#       `:format-buffer`) reformats through `prolog-fmt`.
#
#   require-module prolog-fmt-save
#       Does the same, and additionally reformats the buffer right before
#       each write (BufWritePre).
#
#   prolog-fmt-save-hook
#       Enables formatting before writes for the current buffer only.
#
# Override the invoked binary (e.g. to enable SWI-Prolog extensions or point
# at a non-PATH binary) via the `prolog_fmt_cmd` option:
#
#   require-module prolog-fmt
#   set-option global prolog_fmt_cmd 'prolog-fmt --swi'
#
# `formatcmd` and the `:format` / `:format-buffer` commands come from the core
# `rc/tools/format.kak`, which Kakoune autoloads at startup.

define-command -docstring "Format the current buffer with prolog-fmt before each write" \
    prolog-fmt-save-hook %{
    require-module prolog-fmt
    set-option buffer formatcmd %opt{prolog_fmt_cmd}
    remove-hooks buffer prolog-fmt-save
    hook buffer -group prolog-fmt-save BufWritePre .* %{
        format-buffer
    }
    hook -once -always buffer BufSetOption filetype=.* %{
        remove-hooks buffer prolog-fmt-save
    }
}

# Module: prolog-fmt
# ------------------
# Sets `formatcmd` on Prolog buffers so the buffer can be reformatted on demand.
provide-module prolog-fmt %{
    declare-option -docstring "command (and flags) invoked by prolog-fmt; reads Prolog source from stdin and writes formatted source to stdout" \
        str prolog_fmt_cmd 'prolog-fmt'

    hook global -group prolog-fmt BufSetOption filetype=prolog %{
        set-option buffer formatcmd %opt{prolog_fmt_cmd}
        hook -once -always buffer BufSetOption filetype=.* %{
            unset-option buffer formatcmd
        }
    }
}

# Module: prolog-fmt-save
# -----------------------
# Same as `prolog-fmt`, plus reformat the buffer immediately before writing it.
provide-module prolog-fmt-save %{
    require-module prolog-fmt

    hook global -group prolog-fmt-save BufSetOption filetype=prolog %{
        prolog-fmt-save-hook
    }
}
