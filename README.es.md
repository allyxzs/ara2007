[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

# <img src="assets/logo.svg" width="42" alt="logo"> ARA 2007 — Autopilot Decision Notebook

> Ve la bifurcación antes de que el coche tenga que elegir.

## Qué hace

Explica cómo decide la asistencia al conductor: distancia de parada, margen de seguridad, tiempo hasta la colisión y horizonte de sensores, con un nivel de capacidad honesto.

El nivel 2 significa supervisión humana constante; el cuaderno nunca asciende un sistema por optimismo. El asfalto mojado reduce la fricción a la mitad: prueba fricción 0,35 y mira cerrarse el margen.

The web interface is fully trilingual (English by default, Português, Español) with a visible selector and saved preference.

## Entradas

| Campo | | Valor demo |
|---|---|---|
| `speed_kmh` | Velocidad | 60 km/h |
| `gap_m` | Distancia al obstáculo | 45 m |
| `reaction_s` | Reacción del sistema | 0.8 s |
| `friction` | Fricción del asfalto μ | 0.7  |
| `visibility_m` | Visibilidad de sensores | 120 m |
| `level` | Nivel de capacidad (SAE) | 2  |

## Métricas

| Métrica | | Resultado demo |
|---|---|---|
| `stopping_m` | Distancia de parada | 33.56 m |
| `margin_m` | Margen de seguridad | 11.44 m |
| `ttc_s` | Tiempo hasta la colisión | 2.70 s |
| `horizon_s` | Horizonte de sensores | 7.20 s |
| `score` | Nota de decisión | 60.0 /100 |

## Demo (determinista, sin conexión)

```console
$ ./bin/ara2007 demo
stopping_m: 33.56 m
margin_m: 11.44 m
ttc_s: 2.70 s
horizon_s: 7.20 s
score: 60.0 /100
verdict: mid
```

## Captura de pantalla

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

Cero dependencias, solo biblioteca estándar. El servidor escucha solo en **127.0.0.1:20070**.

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

## Pruebas

`make check` ejecuta las pruebas (incluidas las comprobaciones trilingües EN/PT/ES), regenera el gráfico y lo compara byte a byte, y ejecuta la demo y el comando principal en el ejemplo.

## Privacidad

Local y privado: sin nube, sin telemetría, sin peticiones externas. Tu escenario nunca sale de esta máquina.

## Límites honestos

Modelo educativo. No certifica ningún vehículo ni sustituye el manual del fabricante y la ley de tráfico.

## Licencia

MIT © 2026 allyxzs. Ver [LICENSE](LICENSE).
