<p align="center"><img src="assets/demo.gif" alt="ARA 1419 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1419 logo" width="120"></p>

# ARA 1419 — Near-Earth Asteroid Tracker

**Aproximações em distâncias lunares, com tamanho, velocidade e energia — só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1419/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1419 transforma uma lista de aproximações nas unidades que realmente significam algo: distâncias lunares (1 DL = 384.400 km), unidades astronômicas e uma estimativa de energia cinética em megatons a partir do diâmetro (esfera rochosa a 3.000 kg/m³) e da velocidade relativa. As aproximações são ordenadas por data, sinalizadas por nível de atenção e plotadas num corredor em escala log.

- Distância mínima em km, distâncias lunares e UA
- Energia cinética em megatons a partir de tamanho e velocidade
- Níveis de atenção: rotina, vale observar, muito próxima
- CLI + API JSON local, demonstração determinística offline
- Trilingual interface EN (default) / PT / ES with saved preference

## Interface

![ARA 1419](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust, no external crates)

```bash
./bin/ara1419 demo
./bin/ara1419 track exemplo/approaches.json
./bin/ara1419 grafico assets/grafico.svg
./bin/ara1419 serve   # http://127.0.0.1:14190
make check
```

## Demonstração determinística

```text
ARA 1419 — Near-Earth Asteroid Tracker (demo, 2026-12-18)
- 2026 XA1 (fictional)     2026-12-24    0.619 LD   12.5 km/s      2.673 Mt  close
- 2026 ZK2 (fictional)     2026-12-30   18.500 LD   22.4 km/s      0.549 Mt  routine
- 2026 YB7 (fictional)     2027-01-03    2.400 LD   18.2 km/s    107.445 Mt  watch
- 2027 AC3 (fictional)     2027-01-19    8.900 LD    9.8 km/s    537.076 Mt  watch
4 approaches · closest 0.619 LD · largest 310 m
```

## Exemplo de entrada

Dados fictícios e fixos (data de referência 2026-12-18), totalmente offline. Veja [`exemplo/`](exemplo/).

## API local

| Method | Route | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1419","porta":14190}` — verificação de saúde |
| GET | `/api/demo` | dados determinísticos da demonstração |
| POST | `/api/track` | calcula a partir de um objeto JSON (ou `{"items":[...]}`) |

## Testes

```bash
make check
```

Os testes cobrem conversão para distâncias lunares, escala de energia, níveis de atenção, ordenação por data, o parser JSON, a página trilíngue (mesmas chaves i18n em EN/PT/ES) e os três READMEs linkados.

## Privacidade

Tudo roda na sua máquina: o servidor escuta só em `127.0.0.1`, sem telemetria, sem CDN e sem chamada de rede externa. Suas entradas nunca saem do computador.

## Limites honestos

Rastreador educacional, não um sistema de defesa planetária: usa só os números que você digita, assume um corpo rochoso esférico e não sabe nada de probabilidade de impacto. Para objetos reais, use dados da NASA CNEOS / ESA NEOCC. Os asteroides da demonstração são fictícios.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
