" wnn.vim: pick files with wnn from vim or neovim.
" Install by copying this file to a `plugin` directory on 'runtimepath'.
"   :Wnn [dir]   open wnn; every file picked is opened in vim
" Set g:wnn_command to the wnn executable when it is not on PATH.

if exists('g:loaded_wnn')
  finish
endif
let g:loaded_wnn = 1

let g:wnn_command = get(g:, 'wnn_command', 'wnn')
let s:terminals = {}

function! s:open_picked(picks) abort
  if !filereadable(a:picks)
    return
  endif
  let l:paths = readfile(a:picks)
  call delete(a:picks)
  for l:index in range(len(l:paths))
    let l:command = l:index == 0 ? 'edit' : 'badd'
    execute l:command fnameescape(l:paths[l:index])
  endfor
endfunction

function! s:finish(picks) abort
  let l:buffer = remove(s:terminals, a:picks)
  if bufexists(l:buffer)
    execute 'silent! bdelete!' l:buffer
  endif
  call s:open_picked(a:picks)
endfunction

function! s:nvim_exit(picks, job, status, event) abort
  call s:finish(a:picks)
endfunction

function! s:vim_exit(picks, job, status) abort
  call timer_start(0, {-> s:finish(a:picks)})
endfunction

function! s:start(command, picks) abort
  if has('nvim')
    enew
    call termopen(a:command, {'on_exit': function('s:nvim_exit', [a:picks])})
    let s:terminals[a:picks] = bufnr('%')
    startinsert
  else
    let s:terminals[a:picks] = term_start(a:command, {
          \ 'curwin': 1,
          \ 'exit_cb': function('s:vim_exit', [a:picks]),
          \ })
  endif
endfunction

function! s:wnn(directory) abort
  let l:picks = tempname()
  let l:command = [g:wnn_command, '--pick', l:picks]
  if !empty(a:directory)
    call add(l:command, expand(a:directory))
  endif
  call s:start(l:command, l:picks)
endfunction

command! -nargs=? -complete=dir Wnn call s:wnn(<q-args>)
