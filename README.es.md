# ARA 1343 · Explorador de Cine Clásico

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![Demo de ARA 1343](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo de ARA 1343">

> **Un haz de proyector sobre una constelación de películas clásicas, personas y motivos.**

ARA 1343 · Explorador de Cinema Clássico — descobre conexões e curiosidades de cinema clássico (família ARA 13xx). Es un agente Rust local y privado (cero crates externos) que modela el cine clásico como un grafo de **películas, personas y motivos** y responde tres preguntas: cuál es el **camino más corto** (BFS) entre dos nodos, qué nodos son los **centros** (grado y centralidad de cercanía) y qué **curiosidades** ocupan los primeros lugares (mayor centro, camino más corto más largo, motivo que conecta más películas, persona que enlaza más películas, película más antigua).

La interfaz es un panel oscuro premium en cian neón: un proyector de rollos girando lanza su haz sobre una pantalla-constelación brillante donde haces clic en dos nodos para trazar su conexión. La interfaz completa es trilingüe — inglés (predeterminado), portugués y español — con selector visible y preferencia guardada.

## Ejemplo real (demo determinística)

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

Explora tu propio grafo con el archivo de ejemplo:

```console
$ ./bin/ara1343 explore exemplo/grafo.json
shortest path (3 steps): Marco Lume —[starred]→ Harbor Lights —[directed]→ Ada Vale —[directed]→ The Last Reel
```

![Interfaz de ARA 1343](assets/print.png)

## Gráfico de la constelación

Generado por el propio agente (`./bin/ara1343 grafico assets/grafico.svg`, determinístico byte a byte):

![Gráfico de la constelación](assets/grafico.svg)

## Cómo ejecutar

Requiere toolchain de Rust (cargo). Sin crates externos, sin red.

```sh
make build     # cargo build --release
make demo      # demo determinística en la terminal
make serve     # UI web + API en http://127.0.0.1:13430
make test      # cargo test
make grafico   # regenera assets/grafico.svg
make assets    # regenera logo/print/demo.gif (Python + PIL)
make check     # pruebas + diff del gráfico + demo + ejemplo
./bin/ara1343 --version
./bin/ara1343 demo --lang es   # la CLI también habla pt/es
```

Formato de entrada (`exemplo/grafo.json`): objeto JSON con `nodes` (`id`, `name`, `kind` = `film|person|motif`, `year` opcional), `edges` (`a`, `b`, `relation`) y `from`/`to` opcionales con los ids para el camino más corto.

## API (solo 127.0.0.1:13430)

| Ruta | Descripción |
|---|---|
| `GET /` | Interfaz proyector trilingüe (EN/PT/ES) |
| `GET /api/health` | `{"ok":true,"agente":"ara1343","porta":13430}` |
| `GET /api/demo` | Constelación demo: nodos, aristas, centros, curiosidades, camino de ejemplo |
| `POST /api/explore` | Cuerpo `{"from":"ines-prata","to":"silent-orchard"}` para el grafo demo, o grafo completo `{"nodes":[...],"edges":[...],"from":...,"to":...}` |

## Pruebas

`cargo test` ejecuta la suite de integración en `tests/integracao.rs`: caminos más cortos BFS (incluidos nodos desconectados/desconocidos), consistencia de grado/centralidad, curiosidades ordenadas, validación del grafo, el JSON de ejemplo, generación determinística del gráfico y cobertura trilingüe (claves equivalentes EN/PT/ES, selector visible, preferencia en `localStorage`, inglés predeterminado y los tres README enlazándose).

## Privacidad

Todo se ejecuta localmente: el servidor escucha solo en `127.0.0.1:13430`, sin telemetría, sin CDN y sin peticiones externas. Tu grafo nunca sale de esta máquina.

## Límites honestos

La constelación de la demo es **ficticia y fija** (películas y personas inventadas, fecha de referencia 2026-12-17) — no es una base de datos de historia del cine. Los resultados describen solo el grafo que aportas: la centralidad es grado/cercanía simple, las curiosidades son heurísticas transparentes con puntuación visible y las relaciones son no dirigidas. Aporta tu propio grafo para colecciones reales.

## Licencia

MIT © 2026 allyxzs — mira [LICENSE](LICENSE).
