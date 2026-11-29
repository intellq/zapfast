# winit (cópia do fork crmne/winit)

Cópia de [crmne/winit](https://github.com/crmne/winit) `apps-0.30` no commit
`ed7caa9`, ligada pelo `[patch.crates-io]`
do `Cargo.toml` do ZapFast. Os manifestos (`Cargo.toml` e `dpi/Cargo.toml`)
trocam os campos herdados do workspace pelos valores do commit; sem
`examples`, `tests` nem `docs`.

Mudança de comportamento (`src/platform_impl/linux/wayland/seat/dnd.rs`):

- Durante o arrasto de arquivos, o protocolo `wl_data_device` entrega a posição
  do ponteiro (`enter` e `motion`), mas o winit a descartava e a janela só sabia
  que havia arquivos sobre ela. Agora cada `enter`/`motion` do arrasto vira um
  `WindowEvent::CursorMoved` (posição lógica convertida pela escala da janela),
  e o fim do arrasto (cancelado ou solto) vira `CursorLeft`.
- O ZapFast usa isso para trocar de conversa ao segurar o arquivo sobre um
  contato da lista.
- Só o Wayland foi mudado. No X11 e no Windows o arrasto continua sem posição
  (o ZapFast então mostra o aviso de envio como antes).
- No Windows a posição chegou a ser repassada (`drop_handler.rs`) e foi
  retirada: com ela o Windows deixava de chamar `Drop` e `DragLeave` (testado
  em 03/10/2026, com a posição entregue na hora, postada na fila, guardada numa
  variável ou com todos os eventos do arrasto adiados). O arquivo não era
  enviado e a borda ficava presa. Sem posição, soltar envia para a conversa
  aberta, como no upstream.

Quando o `Cargo.toml` mudar o commit do fork, copiar de novo e reaplicar. Se
o fork passar a repassar a posição do arrasto, apagar esta cópia e voltar à
fonte git.

## Compatibilidade com egui 0.36.2 e macOS

Aplicados seletivamente de crmne/winit, até `59ebfb727b8c83fcd28f8ca59c3733e32b4b4e9b`:

- `59ebfb72`: evento `Ime::DeleteSurrounding` e substituição do caractere
  pelo seletor de acentos do macOS, usado pelo egui `1cc61c8`.
- `63c7c72a`: ao sair do loop, fechar somente janelas do winit para preservar
  o item de bandeja do macOS.
- `0bed9dc0`: inicializar corretamente após o lançamento anterior do AppKit.

Não aplicado `3f3bbca5`, que muda a leitura do clipboard Wayland. Os arquivos
Wayland, incluindo `seat/dnd.rs`, permanecem iguais à versão local anterior.
A mudança de clipboard segue adiada por decisão do usuário.

## Perda de monitor (29/11/2026)

Aplicados de crmne/winit, até `e85070917e34c420b6273785820a9e29ca10dae1`, junto
com o egui `df1eace` do upstream (crmne/spotifast#1067):

- `9f58fafa`: no Wayland, saídas e seats anunciados com o app rodando são
  ligados depois de uma ida e volta ao compositor, o que evita a queda ao
  reabrir a janela após fechar a tampa ou desligar um monitor.
- `6a4d012f`: no macOS, o redesenho espera a mudança de escala pendente.
- `e8507091`: no Windows, a janela mantém o tamanho mínimo quando sai de um
  monitor removido.

Não aplicado `dc09323e` (seletor de acentos do macOS), que não encaixa na
`view.rs` desta cópia.
