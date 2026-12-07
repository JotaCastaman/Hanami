//! Coisas compartilhadas entre os módulos.

use std::io::{self, Write};

/// Pede ao kernel que mande SIGTERM para este processo quando o pai (o waybar)
/// morrer. Chamar logo no começo do `main`. É isso que impede processos
/// órfãos e duplicados depois de matar o waybar com super+esc.
pub fn die_with_parent() {
    // SAFETY: só chamadas simples da libc, sem ponteiros envolvidos.
    unsafe {
        let parent = libc::getppid();
        libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM as libc::c_ulong);
        // Se o pai morreu entre as duas linhas acima, ninguém vai nos avisar.
        if libc::getppid() != parent {
            std::process::exit(0);
        }
    }
}

/// Escreve uma linha no stdout e dá flush na hora (o waybar lê linha a linha).
///
/// O Rust ignora SIGPIPE por padrão, então se o waybar fechar o pipe o erro
/// (`BrokenPipe`) volta aqui e quem chamou decide sair. Nada de `println!`,
/// que dá panic nesse caso.
pub fn emit(line: &str) -> io::Result<()> {
    let mut out = io::stdout().lock();
    writeln!(out, "{line}")?;
    out.flush()
}

/// O waybar interpreta o texto como markup do Pango: `&`, `<` e `>` precisam
/// ser escapados, senão "Simon & Garfunkel" quebra o módulo.
pub fn escape_markup(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}
