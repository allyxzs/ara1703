# ARA 1703 — Training Load Planner

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1703 logo">

> Equilibre semanas duras e recuperação, um degrau de cada vez.

## O que faz

Planeja a carga semanal a partir de minutos × PSE de cada sessão, calcula carga diária, monotonia, tensão, razão carga aguda:crônica e equilíbrio de recuperação, e sinaliza saltos arriscados antes que virem lesão.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Demo (offline, determinística)

```console
$ ./bin/ara1703 demo
Mon load    420 AU
Tue load      0 AU
Wed load    560 AU
Thu load    360 AU
Fri load      0 AU
Sat load    900 AU
Sun load    200 AU
weekly load 2440 AU | ACWR 1.16 (sweet) | monotony 1.17 | strain 2860
rest days 2 | hard days 1 | balance 66/100 | recommendation: hold
```

## Como rodar

```console
./bin/ara1703 serve        # http://127.0.0.1:17030
./bin/ara1703 plan exemplo/sessoes.json
./bin/ara1703 grafico assets/grafico.svg
make check
```

Só local: o servidor escuta em `127.0.0.1:17030`. Sem rede externa, sem telemetria, sem dependências — só biblioteca padrão. A interface web é trilíngue completa (seletor EN/PT/ES, preferência salva no navegador, inglês por padrão).

## API

`GET /api/health` → `{"ok":true,"agente":"ara1703","porta":17030}` · `GET /api/demo` · `POST /api/plan` com o JSON de exemplo.

## Testes

`make check` roda a suíte de testes (incluindo cobertura trilíngue de UI/READMEs), regenera o gráfico e confere byte a byte, e executa a demo e o comando principal no exemplo incluído.

## Privacidade

Tudo roda na sua máquina. Seus dados nunca saem de `127.0.0.1`; a única preferência guardada é o idioma da interface no localStorage.

## Limites honestos

Os dados da demo são fictícios e determinísticos. As fórmulas estão documentadas no código e são intencionalmente simples; trate as saídas como estimativas de planejamento.

⚠️ Orientação de treino apenas — não substitui avaliação médica. Dor ou fadiga persistente exige profissional qualificado.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
