<p align="center">
  <img src="assets/thumbnail.png" alt="prometheuscs: simulador de circuitos eletrônicos em Rust, mostrando um conversor boost" width="720">
</p>

Um simulador de circuitos eletrônicos para o desktop, escrito em Rust. É uma reescrita nativa do
[CircuitJS1](https://github.com/pfalstad/circuitjs1), o simulador que roda no navegador, com
interface GTK4 / libadwaita e um canvas acelerado por GPU.

Você monta o circuito na tela com resistores, capacitores, fontes, transistores, portas lógicas,
amplificadores operacionais e mais de cem outros componentes, aperta **Executar** e vê as tensões
e as correntes se moverem ao vivo: a cor dos fios mostra a tensão, os pontos amarelos mostram a
corrente, e os osciloscópios traçam as formas de onda.

## De onde vem

Este projeto existe por causa do trabalho de **Paul Falstad**, autor do *Circuit Simulator*
original, um dos simuladores de circuitos interativos mais conhecidos e usados no ensino de
eletrônica. O CircuitJS1 é a versão dele para o navegador, à qual **Iain Sharp** também deu
contribuições importantes; os dois assinam os direitos autorais do código.

O porte para Rust e as melhorias deste projeto são de **Julio C. B. Gardona**.

O prometheuscs é um **porte** dessa obra, não uma criação independente:

- os modelos dos componentes, a análise nodal modificada e o formato de arquivo seguem o
  original, e foram traduzidos linha a linha de onde isso foi possível;
- os 373 circuitos de exemplo, as traduções e os ícones vêm do CircuitJS1 (veja
  [assets/ATTRIBUTION.md](assets/ATTRIBUTION.md));
- os resultados são conferidos contra gravações feitas no próprio CircuitJS1.

A referência é o **CircuitJS 5.0.4**, a versão atual do original, reescrita em TypeScript. O
porte começou da versão Java (4.1.5.1js) e depois recebeu as novidades da 5.x: as fontes
controladas de dois terminais, as expressões que leem o circuito pelo nome (`v(nome)`,
`i(nome)`), os rótulos de voltímetros e amperímetros e as demais listadas em
[specs/006-circuitjs5-feature-sync/](specs/006-circuitjs5-feature-sync/spec.md).

Se você gosta deste programa, o crédito do simulador original é de Paul Falstad e Iain Sharp; o
do porte em Rust e das melhorias, de Julio C. B. Gardona. O original está em
<https://github.com/pfalstad/circuitjs1> e a versão online em <https://www.falstad.com/circuit/>.

## O que é diferente

- **Nativo.** Roda como um programa comum, sem navegador. A simulação fica numa thread própria,
  então a janela não trava mesmo com circuitos grandes.
- **Compatível com os arquivos do original.** Abre e salva o mesmo formato (texto e XML) do
  CircuitJS 5.0.4, inclusive os circuitos feitos com as novidades da versão 5, e os links de
  compartilhamento são gerados no formato do CircuitJS1.
- **Rápido.** O solver usa fatoração LU esparsa. Em medições feitas aqui, um circuito de 500
  elementos é desenhado com folga para mais de 150 quadros por segundo, e a janela abre em cerca
  de um segundo (números e método em [tests/bench/README.md](tests/bench/README.md)).
- **Modular.** Cada família de componentes é um *feature* do Cargo e pode ser removida da
  compilação sem quebrar o resto.
- **Em português.** A interface está traduzida, e o programa traz mais 14 línguas herdadas do original (Opções > Idioma).

## Imagens

**Circuito RLC** com a corrente (pontos amarelos), a tensão (cor dos fios) e três osciloscópios
mostrando a oscilação amortecida:

![Circuito RLC com três osciloscópios](assets/screenshots/circuito-rlc.png)

**Conversor boost** com um slider para o ciclo de trabalho, um osciloscópio da onda quadrada que
liga o transistor e outro da tensão de saída (13,9 V a partir de 5 V):

![Conversor boost com sliders e osciloscópios](assets/screenshots/conversor-boost.png)

**Gerador de onda senoidal** com a forma de onda, o espectro de frequências (pico em 156 Hz) e o
botão para tocar o áudio gravado (o amplificador em ciano é o componente destacado sob o
ponteiro):

![Gerador senoidal com osciloscópio e espectro](assets/screenshots/gerador-senoidal-espectro.png)

**Menu Desenhar**, com todas as categorias de componentes, e um filtro passa-tudo com onda
quadrada:

![Menu Desenhar e um circuito com amplificador operacional](assets/screenshots/menu-desenhar.png)

## Como usar

```bash
cargo run --release --features gui
```

Dentro do programa, abra o menu **Exemplos de Circuitos** e escolha um circuito (por exemplo
*Circuito RLC*) para ver tudo funcionando. O passo a passo, com todas as funções, está em
[docs/guia-do-usuario.md](docs/guia-do-usuario.md).

### Requisitos para compilar

- Rust 1.99 ou mais novo (edição 2024)
- GTK 4 (4.12 ou mais novo) e os arquivos de desenvolvimento do libadwaita 1.x
- Uma sessão com OpenGL 3.3 / GLES 3. Sem aceleração por hardware ele funciona, mais devagar, e o
  programa avisa quando isso acontece.

Para o motor sozinho (sem janela), compile sem `--features gui`: o formato de arquivo, os
elementos, o solver e os osciloscópios não dependem do GTK.

## Documentação

| Documento | Para quê |
|-----------|----------|
| [docs/guia-do-usuario.md](docs/guia-do-usuario.md) | Todas as funções do simulador e como usá-las |
| [docs/arquitetura.md](docs/arquitetura.md) | Como o programa é organizado, para quem vai mantê-lo |
| [docs/exemplos/](docs/exemplos/README.md) | Documentação científica de cada circuito de exemplo (teoria, equações, resultados esperados) |
| [docs/glossario-simbolos.md](docs/glossario-simbolos.md) | O que significa cada símbolo ($V_t$, $I_D$, $V_{GS}$...) e cada campo das tabelas de componentes dos exemplos |
| [docs/adding-a-component.md](docs/adding-a-component.md) | Como acrescentar um componente novo (em inglês) |
| [docs/exemplos/README.md](docs/exemplos/README.md) | O que cada circuito de exemplo mostra |
| [tests/compat/README.md](tests/compat/README.md) | Como a compatibilidade com o original é conferida |
| [tests/bench/README.md](tests/bench/README.md) | Medidas de desempenho |
| [specs/001-circuit-simulator-migration/](specs/001-circuit-simulator-migration/) | Especificação, plano e lista de tarefas da migração |
| [specs/006-circuitjs5-feature-sync/](specs/006-circuitjs5-feature-sync/) | As novidades do CircuitJS 5.x trazidas para cá |

## Qualidade

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

O CI também compila e testa o projeto deixando de fora, uma de cada vez, cada uma das doze
famílias de componentes. Código de produção não usa `unwrap`, `expect` nem `panic!`.

## Licença

GPL-2.0-or-later, os mesmos termos do CircuitJS1 (copyright Paul Falstad e Iain Sharp), de onde
este projeto deriva. Veja [LICENSE](LICENSE).

Porte em Rust e melhorias: Julio C. B. Gardona.

Política dos arquivos-fonte:

- Todo arquivo começa com `// SPDX-License-Identifier: GPL-2.0-or-later`.
- Os arquivos traduzidos do CircuitJS1 mantêm a linha `// Derived from CircuitJS1 (C) Paul
  Falstad and Iain Sharp`.
- Os recursos importados (exemplos, traduções, ícones) estão listados em
  [assets/ATTRIBUTION.md](assets/ATTRIBUTION.md).
