[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

# <img src="assets/logo.svg" width="42" alt="logo"> ARA 2007 — Autopilot Decision Notebook

> Veja a bifurcação antes que o carro precise escolher.

## O que faz

Explica como a assistência ao motorista decide: distância de parada, margem de segurança, tempo até a colisão e horizonte dos sensores, com nível de capacidade honesto.

Nível 2 significa supervisão humana constante; o caderno nunca promove um sistema por otimismo. Pista molhada reduz o atrito à metade: teste atrito 0,35 e veja a margem fechar.

The web interface is fully trilingual (English by default, Português, Español) with a visible selector and saved preference.

## Entradas

| Campo | | Valor demo |
|---|---|---|
| `speed_kmh` | Velocidade | 60 km/h |
| `gap_m` | Distância ao obstáculo | 45 m |
| `reaction_s` | Reação do sistema | 0.8 s |
| `friction` | Atrito da pista μ | 0.7  |
| `visibility_m` | Visibilidade dos sensores | 120 m |
| `level` | Nível de capacidade (SAE) | 2  |

## Métricas

| Métrica | | Resultado demo |
|---|---|---|
| `stopping_m` | Distância de parada | 33.56 m |
| `margin_m` | Margem de segurança | 11.44 m |
| `ttc_s` | Tempo até a colisão | 2.70 s |
| `horizon_s` | Horizonte dos sensores | 7.20 s |
| `score` | Nota da decisão | 60.0 /100 |

## Demo (determinística, offline)

```console
$ ./bin/ara2007 demo
stopping_m: 33.56 m
margin_m: 11.44 m
ttc_s: 2.70 s
horizon_s: 7.20 s
score: 60.0 /100
verdict: mid
```

## Print da interface

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Como rodar

Zero dependências, só biblioteca padrão. O servidor escuta só em **127.0.0.1:20070**.

```console
./bin/ara2007 demo
./bin/ara2007 decide exemplo/cenario.json
./bin/ara2007 grafico assets/grafico.svg
./bin/ara2007 serve        # http://127.0.0.1:20070
./bin/ara2007 --version
```

## API JSON

- `GET /api/health` → `{"ok":true,"agente":"ara2007","porta":20070}`
- `GET /api/demo` → demo scenario result as JSON
- `POST /api/decide` → JSON body with the input fields above; missing fields use demo defaults, values are clamped to safe ranges

## Testes

`make check` roda os testes (incluindo as conferências trilíngues EN/PT/ES), regenera o gráfico e compara byte a byte, e executa a demo e o comando principal no exemplo.

## Privacidade

Local e privado: sem nuvem, sem telemetria, sem requisições externas. Seu cenário nunca sai desta máquina.

## Limites honestos

Modelo educacional. Não certifica nenhum veículo nem substitui o manual do fabricante e a lei de trânsito.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
