# ARA 1703 — Training Load Planner

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1703 logo">

> Equilibra semanas duras y recuperación, un escalón a la vez.

## Qué hace

Planifica la carga semanal desde minutos × RPE de cada sesión, calcula carga diaria, monotonía, tensión, razón carga aguda:crónica y equilibrio de recuperación, y señala saltos riesgosos antes de que se vuelvan lesión.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Demo (sin conexión, determinista)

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

## Cómo ejecutarlo

```console
./bin/ara1703 serve        # http://127.0.0.1:17030
./bin/ara1703 plan exemplo/sessoes.json
./bin/ara1703 grafico assets/grafico.svg
make check
```

Solo local: el servidor escucha en `127.0.0.1:17030`. Sin red externa, sin telemetría, sin dependencias — solo biblioteca estándar. La interfaz web es trilingüe completa (selector EN/PT/ES, preferencia guardada en el navegador, inglés por defecto).

## API

`GET /api/health` → `{"ok":true,"agente":"ara1703","porta":17030}` · `GET /api/demo` · `POST /api/plan` con el JSON de ejemplo.

## Pruebas

`make check` ejecuta la suite de pruebas (incluida la cobertura trilingüe de UI/READMEs), regenera el gráfico y lo compara byte a byte, y corre la demo y el comando principal con el ejemplo incluido.

## Privacidad

Todo corre en tu máquina. Tus datos nunca salen de `127.0.0.1`; la única preferencia guardada es el idioma de la interfaz en localStorage.

## Límites honestos

Los datos de la demo son ficticios y deterministas. Las fórmulas están documentadas en el código y son intencionalmente simples; trata las salidas como estimaciones de planificación.

⚠️ Solo orientación de entrenamiento — no sustituye la evaluación médica. Dolor o fatiga persistente requiere un profesional cualificado.

## Licencia

MIT © 2026 allyxzs. Ver [LICENSE](LICENSE).
