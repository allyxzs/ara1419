<p align="center"><img src="assets/demo.gif" alt="ARA 1419 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1419 logo" width="120"></p>

# ARA 1419 — Near-Earth Asteroid Tracker

**Aproximaciones en distancias lunares, con tamaño, velocidad y energía — solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1419/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1419 convierte una lista de aproximaciones en las unidades que realmente significan algo: distancias lunares (1 DL = 384.400 km), unidades astronómicas y una estimación de energía cinética en megatones desde el diámetro (esfera rocosa a 3.000 kg/m³) y la velocidad relativa. Las aproximaciones se ordenan por fecha, se marcan por nivel de atención y se grafican en un corredor en escala log.

- Distancia mínima en km, distancias lunares y UA
- Energía cinética en megatones desde tamaño y velocidad
- Niveles de atención: rutina, vale observar, muy cercano
- CLI + API JSON local, demostración determinista sin conexión
- Trilingual interface EN (default) / PT / ES with saved preference

## Interfaz

![ARA 1419](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust, no external crates)

```bash
./bin/ara1419 demo
./bin/ara1419 track exemplo/approaches.json
./bin/ara1419 grafico assets/grafico.svg
./bin/ara1419 serve   # http://127.0.0.1:14190
make check
```

## Demostración determinista

```text
ARA 1419 — Near-Earth Asteroid Tracker (demo, 2026-12-18)
- 2026 XA1 (fictional)     2026-12-24    0.619 LD   12.5 km/s      2.673 Mt  close
- 2026 ZK2 (fictional)     2026-12-30   18.500 LD   22.4 km/s      0.549 Mt  routine
- 2026 YB7 (fictional)     2027-01-03    2.400 LD   18.2 km/s    107.445 Mt  watch
- 2027 AC3 (fictional)     2027-01-19    8.900 LD    9.8 km/s    537.076 Mt  watch
4 approaches · closest 0.619 LD · largest 310 m
```

## Ejemplo de entrada

Datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión. Mira [`exemplo/`](exemplo/).

## API local

| Method | Route | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1419","porta":14190}` — comprobación de estado |
| GET | `/api/demo` | datos deterministas de la demostración |
| POST | `/api/track` | calcula desde un objeto JSON (o `{"items":[...]}`) |

## Pruebas

```bash
make check
```

Las pruebas cubren la conversión a distancias lunares, la escala de energía, los niveles de atención, el orden por fecha, el parser JSON, la página trilingüe (mismas claves i18n en EN/PT/ES) y los tres README enlazados.

## Privacidad

Todo corre en tu máquina: el servidor escucha solo en `127.0.0.1`, sin telemetría, sin CDN y sin llamadas de red externas. Tus datos nunca salen de la computadora.

## Límites honestos

Rastreador educativo, no un sistema de defensa planetaria: usa solo los números que escribes, asume un cuerpo rocoso esférico y no sabe nada de probabilidad de impacto. Para objetos reales usa datos de NASA CNEOS / ESA NEOCC. Los asteroides de la demostración son ficticios.

## Licencia

MIT © 2026 allyxzs. Mira [LICENSE](LICENSE).
