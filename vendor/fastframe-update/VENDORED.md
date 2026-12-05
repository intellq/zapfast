# fastframe-update (cópia do fork intellq)

Cópia de `crates/fastframe-update` de
[crmne/fastframe](https://github.com/crmne/fastframe) na revisão `2695806` (0.18.0 + atualização de dependências,
02/12/2026; sem mudança no crate até `eef4014`; na tag `v0.19.0` só ganhou
`#[non_exhaustive]` e `missing_debug_implementations`, não copiados; o manifesto usa a tag
`v0.19.0` para `fastframe-dirs`; antes na tag `v0.17.1`, commit `ebc7cec`), usada pelo ZapFast do fork no lugar da dependência git.

Mudanças de comportamento:

- `src/detect.rs`, funções `in_user_bin` e `is_the_app`: no Linux, um executável chamado `zapfast` na pasta de
executáveis do usuário (`$XDG_BIN_HOME` ou `~/.local/bin`), fora de pacotes do
sistema, atualiza-se sozinho sem o arquivo `zapfast-portable.txt`. É onde o
`install.sh` do pacote Linux do fork o instala.
- Limpeza adicional das pastas de preparo `.zapfast-update-<16 hex>` ao
  confirmar e iniciar o app (cada uma pode guardar `helper` e `previous`):
  `Receipt::clean_up` (`src/startup.rs`), chamado pelo app depois do
  `acknowledge`, espera o `result.txt` do helper por até dois minutos e apaga
  a pasta se a atualização deu certo; `stage::sweep_beside` (`src/stage.rs`; a `stage::sweep` de outra assinatura é do upstream), chamado
  pelo `intercept` a cada abertura, apaga ao lado do executável as pastas de
  atualizações bem-sucedidas e, uma semana depois da última alteração, as
  demais (falhas, downloads não instalados). A limpeza própria do upstream
  continua disponível nas operações de preparo; os hooks locais acima são
  preservados. `stage::UPDATED` passou a ser o
  começo do `result.txt` de sucesso escrito em `src/helper.rs`.

O manifesto troca os campos herdados do workspace pelos valores da 0.18.0. A dependência
`fastframe-dirs` (caminho relativo no workspace original) aponta para o git do
fastframe na mesma revisão do `Cargo.toml` do app.

Quando o upstream mudar a tag do fastframe no `Cargo.toml`, copiar de novo o
crate da nova tag e reaplicar as mudanças acima.
