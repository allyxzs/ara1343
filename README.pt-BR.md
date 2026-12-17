# ARA 1343 · Explorador de Cinema Clássico

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![Demo do ARA 1343](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo do ARA 1343">

> **Um feixe de projetor sobre uma constelação de filmes clássicos, pessoas e motivos.**

ARA 1343 · Explorador de Cinema Clássico — descobre conexões e curiosidades de cinema clássico (família ARA 13xx). É um agente Rust local e privado (zero crates externas) que modela o cinema clássico como um grafo de **filmes, pessoas e motivos** e responde a três perguntas: qual é o **caminho mais curto** (BFS) entre dois nós, quais nós são os **hubs** (grau e centralidade de proximidade) e quais **curiosidades** ranqueiam mais alto (maior hub, caminho mais curto mais longo, motivo que conecta mais filmes, pessoa que liga mais filmes, filme mais antigo).

A interface é um dashboard escuro premium em ciano neon: um projetor de rolos girando lança o feixe sobre uma tela-constelação brilhante onde você clica em dois nós para traçar a conexão. A interface completa é trilíngue — inglês (padrão), português e espanhol — com seletor visível e preferência salva.

## Exemplo real (demo determinística)

```console
$ ./bin/ara1343 demo
ARA 1343 — Classic Cinema Explorer (demo, 2026-12-17)
15 nodes · 21 connections
shortest path (3 steps): Inês Prata —[starred]→ Midnight Tram —[features]→ Trains —[features]→ Silent Orchard
hubs:
- The Glass Harbor       film    degree  4 centrality 0.29 closeness 0.48
- Midnight Tram          film    degree  4 centrality 0.29 closeness 0.48
- Paper Moon Serenade    film    degree  4 centrality 0.29 closeness 0.45
curiosities:
- [score  60.0] longest shortest path: 5 steps between Lost letters ↔ The Velvet Reel
- [score  40.0] The Glass Harbor is the biggest hub, touching 4 neighbours
- [score  27.0] the motif Rain bridges 3 films
```

Explore seu próprio grafo com o arquivo de exemplo:

```console
$ ./bin/ara1343 explore exemplo/grafo.json
shortest path (3 steps): Marco Lume —[starred]→ Harbor Lights —[directed]→ Ada Vale —[directed]→ The Last Reel
```

![Interface do ARA 1343](assets/print.png)

## Gráfico da constelação

Gerado pelo próprio agente (`./bin/ara1343 grafico assets/grafico.svg`, determinístico byte a byte):

![Gráfico da constelação](assets/grafico.svg)

## Como rodar

Requer toolchain Rust (cargo). Sem crates externas, sem rede.

```sh
make build     # cargo build --release
make demo      # demo determinística no terminal
make serve     # UI web + API em http://127.0.0.1:13430
make test      # cargo test
make grafico   # regenera assets/grafico.svg
make assets    # regenera logo/print/demo.gif (Python + PIL)
make check     # testes + diff do gráfico + demo + exemplo
./bin/ara1343 --version
./bin/ara1343 demo --lang pt   # a CLI também fala pt/es
```

Formato de entrada (`exemplo/grafo.json`): objeto JSON com `nodes` (`id`, `name`, `kind` = `film|person|motif`, `year` opcional), `edges` (`a`, `b`, `relation`) e `from`/`to` opcionais com os ids para o caminho mais curto.

## API (só 127.0.0.1:13430)

| Rota | Descrição |
|---|---|
| `GET /` | Interface projetor trilíngue (EN/PT/ES) |
| `GET /api/health` | `{"ok":true,"agente":"ara1343","porta":13430}` |
| `GET /api/demo` | Constelação demo: nós, arestas, hubs, curiosidades, caminho de exemplo |
| `POST /api/explore` | Corpo `{"from":"ines-prata","to":"silent-orchard"}` para o grafo demo, ou grafo completo `{"nodes":[...],"edges":[...],"from":...,"to":...}` |

## Testes

`cargo test` roda a suíte de integração em `tests/integracao.rs`: caminhos mais curtos BFS (incluindo nós desconectados/desconhecidos), consistência de grau/centralidade, curiosidades ranqueadas, validação do grafo, o JSON de exemplo, geração determinística do gráfico e cobertura trilíngue (chaves equivalentes EN/PT/ES, seletor visível, preferência em `localStorage`, inglês padrão e os três READMEs se linkando).

## Privacidade

Tudo roda localmente: o servidor escuta só em `127.0.0.1:13430`, sem telemetria, sem CDN e sem requisição externa. Seu grafo nunca sai desta máquina.

## Limites honestos

A constelação da demo é **fictícia e fixa** (filmes e pessoas inventados, data de referência 2026-12-17) — não é um banco de dados de história do cinema. Os resultados descrevem só o grafo que você fornece: a centralidade é grau/proximidade simples, as curiosidades são heurísticas transparentes com score visível e as relações são não direcionadas. Traga seu próprio grafo para coleções reais.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
