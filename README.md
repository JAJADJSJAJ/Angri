# Angri — un cerebro artificial que vive solo

![Angri en el bosque: el mapa y lo que piensa](docs/img/visor.png)

Angri es una criatura simulada que nace sin saber nada y aprende a vivir sola en un bosque: qué se come, qué
lastima, cuándo dormir, cómo abrigarse. Nadie le escribe reglas ni recetas, y no usa ningún modelo de lenguaje.
Todo lo aprende de su propio malestar: tiene un cuerpo con necesidades (energía, cansancio, sed, calor, dolor…) y
una química simple (adenosina, cortisol, dopamina). La dopamina es el error de predicción, como en el cerebro.

**Lo que hace hoy**
- Vive en un bosque de 256×256 con día y noche, estaciones, lluvia, ríos y lobos (y, si se prenden, objetos con física). El bosque se pide con `MUNDO=bosque`: sin eso, `angri vivir` usa la grilla chica de 24×14.
- Duerme cuando se cansa y se despierta sola, porque la adenosina sube mientras piensa.
- Arma sus propios conceptos: 4.096 "ideas" que combinan lo que percibe y que nacen y se reciclan con lo vivido.
- Aprende el significado de las palabras viendo si le dijiste la verdad, y te habla: "comida norte" quiere
  decir que quiere comida y va para el norte. Le podés preguntar qué le pasa, e inventarle palabras: aprendió
  sola que "frío" va con su átomo de "calor bajo".
- Un visor web muestra lo que piensa en vivo: qué quiere hacer, qué espera de cada movimiento y cuánto le
  sorprende lo que pasa. Todo eso sale de sus números, no de frases armadas.

![Hablando con ella: lo que entiende y lo que dice](docs/img/visor-alto.png)

**Cómo se trabaja.** Cada pieza se mide en pares (la misma vida con y sin la pieza) en cientos de vidas, en GitHub
Actions. Si no mejora, se apaga y queda anotada abajo con sus números. Este README es la bitácora: 19 etapas,
con lo que anduvo y, sobre todo, lo que no. Todo está en Rust, sin dependencias, y guardar y retomar da la misma
vida bit a bit.

Guía completa de investigación y diseño: https://claude.ai/artifact/2q9F7WwrnzrdKVjJkUAwjg

## Cómo correrlo

Todo en Rust (`rust/`), sin dependencias. Hace falta `cargo` (Rust 1.85 o más nuevo).

```
cd rust
cargo build --release                       # el binario queda en rust/target/release/angri
cargo test --release                        # pruebas (unos 7 s)
target/release/angri vivir --panel          # vive para siempre, con panel en la terminal
target/release/angri vivir --ticks 20000    # vive 20.000 ticks sin panel
target/release/angri visor                  # http://localhost:8080, la mira desde el navegador
target/release/angri vivir --fran --ritmo 20  # con vos adentro: moverte, darle fruta, hablarle (con el visor)
target/release/angri medir 50000 8 -j 8     # vara de medir
```

`angri vivir` guarda la mente en `datos-rust/` (o `--carpeta DIR`, o `ANGRI_DATOS`) y la
próxima vez sigue desde ahí; con Ctrl+C termina el tick, guarda y sale. Para que
"renazca" desde cero, borrá la carpeta. Sin argumentos, `angri` muestra la ayuda.

**Historia:** Angri se escribió primero en Python (`angri/*.py`, `vivir.py`,
`medir.py`...), se pasó entera a Rust dando la misma vida bit a bit, y Python se
borró (paso 3; está en la historia de git hasta el commit `f3ce27d`). Las
etapas de abajo cuentan los comandos de entonces: `python medir.py ...` es hoy
`angri medir ...`, `python comparar.py ...` es `angri comparar ...`,
`python vivir.py` es `angri vivir`, `python visor.py` es `angri visor`, y los
ajustes `CLAVE=VALOR` son los mismos (sin las comillas de Python:
`MUNDO=bosque`). Los dicts de la config se ajustan como `PESO_NECESIDAD.curiosidad=0`.

## Estructura

| Archivo | Región | Qué hace |
|---|---|---|
| `rust/config.txt` | — | Todos los números que se pueden afinar (va metido en el binario; `--config ARCHIVO` usa otro) |
| `rust/src/config.rs` | — | Lee la config y los ajustes `CLAVE=VALOR` |
| `rust/src/azar.rs` | — | Azar propio: PCG32 sembrado con splitmix64 |
| `rust/src/mente.rs` | Hipotálamo, neuromoduladores, ganglios basales | Cuerpo y malestar; química (adenosina, cortisol, dopamina, noradrenalina); actor-crítico que aprende con dopamina |
| `rust/src/extra.rs` | Corteza, hipocampo, tálamo, mente vieja | Predicción (apagada), repaso al dormir, foco (apagado), azar/reflejos como vara |
| `rust/src/lenguaje.rs` | Lenguaje | Maestro, oído (léxico por sorpresa) y habla (pedir) |
| `rust/src/mundo.rs` | El entorno | Grilla 24×14 y bosque 64×64 (zonas, día/noche, estaciones, lluvia, río, comida que cuesta, agua, predador) |
| `rust/src/vida.rs` | El bucle | El tick: se duerme y se despierta solo por adenosina |
| `rust/src/guardar.rs` | — | Guardar/cargar la mente entera como texto (floats con sus bits) |
| `rust/src/vivir.rs` | — | Vida continua, respaldos, panel, foto, `--estado` |
| `rust/src/foto.rs` | — | Foto para el visor y panel de la terminal |
| `rust/src/visor.rs`, `visor.html` | — | Visor web (HTTP mínimo; el pixel art lo dibuja el navegador) |
| `rust/src/medir.rs` | — | `angri medir` y `angri comparar` |
| `rust/src/main.rs` | — | Punto de entrada y modos de una vida (`vida`, `traza`, `foto`, `velocidad`, `retomar`) |
| `rust/src/pruebas.rs`, `rust/pruebas/` | — | `cargo test`: azar, determinismo, retomar, vida de referencia |
| `deploy/` | — | Instalación en el i5 |

## Etapa 1 — mundo y cuerpo ✅

Objetivo: verificar que está **vivo**: que se cansa, se duerme solo, se despierta recuperado y mantiene su equilibrio, sin que nada externo le diga cuándo.
En una prueba de 20.000 ticks durmió 21 veces y terminó con un malestar de 0,10.

## Vara de medir

`python medir.py` corre 5 vidas de 50.000 ticks reproducibles (semillas 0–4) sin tocar `datos/`.
Con `azar` o `reflejos` al final se mide la mente vieja. Para ablaciones: `python medir.py 50000 16 PESO_CURIOSIDAD=0`. Con `-j 12` reparte las vidas en 12 procesos (da idéntico). `python comparar.py 50000 512 "" "PIDE=True" -j 12` compara en pares (misma semilla con A y con B) y da B−A con su error estándar y z. El mundo está calibrado para que sin cerebro **sufra**:
poca comida (tope de 10) y 5 peligros que deambulan.

| Mente (5–8 vidas × 50.000 ticks) | Malestar | Malestar final (último 20 %) | % tiempo con hambre |
|---|---|---|---|
| Azar puro — el piso | 0,57 | 0,58 | ~47 % |
| **Aprende (etapa 2)** | **0,19** | **0,16** | 36 % |
| **Aprende, vida larga (4 × 150.000)** | **0,14** | **0,13** | 17 % |
| Reflejos innatos — la meta | 0,17 | 0,17 | ~27 % |

La comida ahora crece alrededor de 3 **fuentes fijas** (como árboles frutales), así que el mundo tiene
estructura que vale la pena aprender.

### Medir en GitHub Actions

Como el repo es público, GitHub presta gratis runners de 4 núcleos: `.github/workflows/medir.yml`
reparte un `angri comparar` en hasta 20 porciones en paralelo (cada una con `--desde` y `-j 4`, con
`nice`), cada porción guarda sus resultados crudos por par (`--crudo parte.tsv`) y un último trabajo los
junta con `angri juntar crudos/*.tsv`. **Juntar da exactamente la misma tabla que una sola corrida** con
los mismos pares (el número se guarda con todos sus decimales y los pares se ordenan por semilla:
probado con 16 pares de 20.000 ticks en 1 porción contra 4). La tabla sale en el resumen de la corrida y
como artifact `tabla`.

    rust/medir-actions.sh 300000 256 "" "MUNDO=bosque" 16      # lanza, espera y baja la tabla
    gh workflow run medir.yml -f ticks=300000 -f pares=256 -f variante_b="MUNDO=bosque" -f partes=16

Por qué: así las mediciones grandes no ocupan la PC ni el i5. El i5 queda de respaldo (y para vidas
de más de ~5 h por porción, el tope de un trabajo de Actions).

## Etapa 2 — estado

Funciona: sin saber qué es la comida ni el peligro, aprende solo y **en vidas largas supera a los reflejos innatos**.
Lo que todavía se puede mejorar:

- **Hambre:** moverse cuesta energía al instante y la comida es rara, así que a veces aprende que
  "quedarse quieto" es mejor. Con hambre extrema (energía en 0) haga lo que haga se siente igual: no hay señal.
- **Infancia desigual:** en 50.000 ticks algunas vidas tardan mucho en aprender a comer (mucha variación entre vidas).

Arreglado:

- **Se quedaba parado arriba de un peligro:** había aprendido "la X duele" solo cuando tenía hambre; con
  otra necesidad urgente no lo sabía. Ahora hay rasgos que valen para cualquier necesidad. Heridas: de cientos a ~10.
- **Indefensión aprendida:** si de chico casi no comía, nunca aprendía que comer es bueno y se quedaba
  en un círculo vicioso. Ahora **cuanto peor la pasa, más varía lo que hace** (`TEMPERATURA_MALESTAR`).
- **"Olvido" en vidas largas que no era olvido:** aprendía a esquivar las novedades `?` (le bajan la curiosidad
  de más), nadie las consumía y llenaban el mundo hasta encerrar la comida. Ahora tienen tope (`NOVEDAD_MAXIMA`).

Probado y **apagado** porque empeoraba (regla: si no mejora, se saca):

| Idea | Resultado |
|---|---|
| Inanición daña la integridad | Mucho peor |
| Sin noradrenalina (exploración por sorpresa) | Peor: la sorpresa ayuda |
| Calma: aprender más despacio con la experiencia (`CALMA`) | Peor: congela errores de la infancia |
| Memoria de lugares donde se sintió bien (`UMBRAL_RECUERDO`) | Peor: sin consolidación, recuerda ruido |
| Corteza predictiva como fuente de sorpresa (`CORTEZA`, curiosidad en 0) | Igual: 16 vidas 0,190 vs 0,190; 150k 0,149 vs 0,143 |
| Curiosidad por progreso de aprendizaje (`PESO_CURIOSIDAD` 0,1 / 0,3 / 0,5 / 1 / 2 / 5) | No robusta: con 8 vidas peso 1 parecía ganar (0,170 vs 0,190), con 16 vidas pierde (0,221); peso alto lo distrae y pasa hambre |

La memoria de lugares queda en el código para la etapa 4 (hipocampo + sueño), donde tiene más sentido.

## Etapa 3 — estado (probada, apagada)

`angri/corteza.py` antes de cada paso adivina **qué va a encontrar** y **cuánto le va a cambiar el malestar**,
con lo que ve, la necesidad urgente y la zona del mundo. El error de esa adivinanza es la sorpresa real
(noradrenalina), y la **curiosidad** premia que el error *esté bajando* en un tipo de situación (no el error
en sí, para no engancharse con el ruido de los peligros que se mueven al azar). Se guarda en `estado.json`.

Medido honestamente no mejora: el mundo es tan chico que lo que hay en la casilla de al lado ya lo ve, y lo
poco que queda por predecir es casi ruido; la diferencia entre vidas (desvío ~0,07) tapa cualquier efecto.
Lección: medir con 16 vidas, no 8 (con 8 apareció una mejora falsa). Queda en el código para cuando el mundo
tenga cosas que valga la pena predecir (lugares fuera de la vista, ciclos de comida) o para la etapa 4.

## Etapa 4 — estado (probada, apagada)

**Mundo con estaciones** (queda prendido): cada `ESTACION` = 5000 ticks una fuente de comida se seca y brota
lejos. Lo aprendido de memoria deja de valer; el hambre sube (12 % → 26 % con 2 vidas cortas), así que el
mundo ahora sí tiene algo que olvidar y reaprender.

`angri/hipocampo.py` anota cada momento del día y al dormirse: marca **lugares** donde sintió un gran alivio
(se refuerzan si se repiten, la **poda** los debilita noche a noche), y hace **replay** del día priorizando lo
intenso, reentrenando a los ganglios sin vivirlo. Al despertar borra el día.

Medido con 16 vidas de 50.000 ticks (con estaciones):

| Variante | Malestar | Mal. final | % hambre |
|---|---|---|---|
| Sin hipocampo | **0,190** | **0,154** | **37,9** |
| Solo lugares + poda (`REPASOS=0`) | 0,232 | 0,228 | 47,3 |
| Replay solo del crítico (`REPASO_ACTOR=False`) | 0,213 | 0,184 | 40,6 |
| Replay crítico + actor (`APRENDE_REPASO=0.1`) | 0,280 | 0,246 | 62,0 |

Ninguna mejora. El replay del actor es lo peor: repasa acciones elegidas con otra temperatura y con lo que
sabía antes (aprendizaje *off-policy* sin corrección), y la primera noche lo deja trabado (pesos congelados,
hambre 93 % con el repaso al 0,5). Los lugares recordados lo arrastran a fuentes que ya se secaron.
### Segunda vuelta: replay corregido

Dos arreglos: **corrección por importancia** (cada recuerdo pesa ρ = π_hoy/π_entonces, con tope 1, usando la
temperatura con la que eligió) y **borrar un lugar** al llegar y no ver lo que necesitaba
(`BORRAR_LUGAR_VACIO`). Con 32 vidas de 50.000 ticks:

| Variante | Malestar | Mal. final | % hambre | Heridas |
|---|---|---|---|---|
| Sin hipocampo | 0,206 | 0,165 ± 0,082 | 41,5 | 14 ± 14 |
| Replay corregido (`APRENDE_REPASO=0.5`) | **0,181** | **0,128 ± 0,027** | **25,5** | 175 ± 546 |
| Replay corregido (`APRENDE_REPASO=0.1`) | 0,184 | 0,141 | 28,0 | 70 ± 324 |
| Replay sin corrección | 0,396 | 0,396 | 94,8 | 104 |

La corrección es lo que lo hace funcionar: el sueño ahora **mejora** el final de la vida y el hambre, y las
vidas se parecen más entre sí. Pero 6 de 32 vidas caen temprano en una **trampa de piso**: integridad en 0,
quieto sobre una X, cientos de heridas (semilla 25: 3031). Con la integridad ya en 0 lastimarse no cambia
nada, no hay señal que lo saque, y el repaso refuerza el quedarse. Después lo aprende y sale (malestar final
bajo), pero hasta que se resuelva esa trampa queda **apagado**.

### Tercera vuelta: dolor que no se satura (prendido)

`DOLOR` = 3: pisar una X le resta directo a la recompensa (nocicepción), sin pasar por el malestar, así que
se siente aunque la integridad ya esté en 0 o el malestar en su tope. Con 32 vidas de 50.000 ticks:

| Variante | Malestar | Mal. final | % hambre | Heridas |
|---|---|---|---|---|
| Sin dolor, sin sueño (antes) | 0,206 | 0,165 | 41,5 | 14 ± 14 |
| Dolor, sin sueño | 0,194 | 0,156 | 37,4 | 8 ± 4 |
| **Dolor + sueño (replay corregido)** | **0,179** | **0,142** | **28,9** | **7 ± 3** |
| Dolor ×10 + sueño | 0,184 | 0,150 | 30,2 | 4 ± 1 |

La trampa desaparece y el sueño mejora todo, aunque por poco (≈1–2 desvíos estándar de la media): queda
**prendido**.

### Olvido tras cada estación

`medir.py` ahora mide, después de cada cambio de estación, **encuentra** (ticks hasta comer en la fuente
nueva; tope 2500 si no la encuentra) y **ronda vieja** (ticks despierto cerca de la fuente que se secó).
32 vidas de 50.000 ticks:

| Variante | Encuentra | Ronda vieja | % hambre |
|---|---|---|---|
| Sin sueño | 1163 ± 465 | 61 ± 45 | 37,4 |
| **Sueño completo** | 1096 ± 427 | 75 ± 42 | **28,9** |
| Solo lugares, sin replay (`REPASOS=0`) | 1213 | 82 | 32,8 |
| Sueño sin borrar lugares vacíos | 1337 | **184** | 44,9 |

- El sueño **no acelera** el reaprendizaje tras un cambio (1096 vs 1163 está dentro del ruido): lo que gana
  viene de consolidar lo que ya sirve, no de olvidar más rápido.
- Lo que evita la perseveración es **borrar al instante un lugar que llega y encuentra vacío**: sin eso
  ronda la fuente seca 3 veces más y es la peor variante. La poda nocturna sola es demasiado lenta.

## Etapa 5 — estado (probada, apagada)

`angri/talamo.py`: cada necesidad es un módulo que compite por el **foco**. Saliencia = urgencia normalizada
× `GANANCIA_URGENCIA` + un sesgo aprendido según si lo que la alivia (o un peligro) está a la vista. Gana uno
por softmax, con **inercia** (el foco actual tiene ventaja, para no picotear), y el ganador se difunde: es la
necesidad con la que los ganglios eligen y aprenden. El tálamo aprende con la misma dopamina.

32 vidas de 50.000 ticks (con sueño y estaciones):

| Variante | Malestar | Mal. final | % hambre | Encuentra |
|---|---|---|---|---|
| Sin tálamo (foco = necesidad más desviada) | 0,179 | **0,142** | 28,9 | **1096** |
| Tálamo (`GANANCIA_URGENCIA=3`, inercia 0,5) | 0,186 | 0,155 | 33,5 | 1229 |
| Tálamo sin inercia | 0,183 | 0,161 | 30,7 | 1255 |
| Tálamo con urgencia ×10 | **0,173** | 0,143 | **24,8** | 1329 |

No mejora de forma clara: cuanto más manda la urgencia, más se parece a no tener tálamo. Lo que aprende tiene
sentido: atender a la **energía cuando no ve comida** (sesgo +1,0) y no cuando la ve (−1,2), porque ir a la
comida visible ya lo hacen los ganglios con cualquier foco. Es decir, el foco sirve para *buscar*, no para
*agarrar*. Pero en este mundo hay una sola cosa urgente a la vez casi siempre (coincide con la más desviada
78–92 % del tiempo), así que no hay mucho por lo que competir. Queda en el código para cuando haya módulos
de verdad distintos (corteza, recuerdos, lenguaje) y no solo necesidades.

## Etapa 6 — estado (prendida)

`angri/maestro.py`: un maestro chico (con reglas, sin librerías) ve todo el mundo; cuando lo que Angri necesita
no está a la vista, con probabilidad `PROB_HABLA` le dice dos palabras: qué es y para dónde queda. Las palabras
son sílabas mezcladas por semilla: Angri no nace sabiendo ninguna. Lo oído suena `MEMORIA_PALABRA` ticks en la
memoria de trabajo y el actor tiene rasgos (palabras oídas, movimiento) que aprende con la misma dopamina.

32 vidas de 50.000 ticks (con sueño y estaciones):

| Variante | Malestar | Mal. final | % hambre | Encuentra |
|---|---|---|---|---|
| Sin maestro (etapa 5) | 0,179 | 0,142 | 28,9 | 1096 |
| Palabras sueltas | 0,217 | 0,182 | 41,7 | 1352 |
| Palabras sueltas, habla ×5 | 0,266 | 0,224 | 58,1 | 1629 |
| Palabras sueltas, maestro que miente | 0,193 | 0,165 | 31,3 | 1122 |
| **Frase entera** | **0,156** | **0,130** | **18,1** | **935** |
| Frase entera + sueltas | 0,180 | 0,142 | 27,9 | 1031 |
| Frase entera, maestro que miente | 0,187 | 0,140 | 28,3 | 1232 |

- Con **palabras sueltas empeora**, y más cuanto más habla: la palabra de la *cosa* ("comida") aparece en cada
  frase, se queda con el crédito y se vuelve una manía de dirección fija (sirve para la fuente de esta estación
  y después estorba), tapando a las palabras de dirección.
- Con **la frase entera como unidad** mejora en todas las métricas (hambre 29 → 18 %), y el control con un
  maestro que miente no mejora: lo que ayuda es el *contenido*, no oír algo.
- Todavía no compone (no sabe que "norte" significa lo mismo en "comida norte" y "cama norte") ni habla él.
  Eso es lo siguiente: separar significado de palabra sin la manía, y producción.

### Etapa 6b — palabras con significado propio, aprendido por sorpresa

`Oido` (en `angri/maestro.py`): al oír una frase, Angri **apuesta** para dónde va a aparecer lo que busca,
combinando lo que cree que significa cada palabra. Cuando lo ve, la diferencia entre la apuesta y lo que pasó
(la **sorpresa**) corrige cada palabra (Rescorla-Wagner). "Comida" aparece con todas las direcciones y queda sin
dirección; "norte" se queda con la suya. Tiene un **piso** de aprendizaje (nunca deja de corregirse) y
**confianza en el maestro**: arranca creyéndole todo, como un chico, y baja si lo que le dice no le sirve.
Los ganglios tienen un rasgo nuevo: "voy adonde me dijeron".

32 vidas de 50.000 ticks:

| Variante | Malestar | % hambre | Entiende | Frase nunca oída | Confianza | Reaprende tras cambio |
|---|---|---|---|---|---|---|
| Sin maestro | 0,179 | 28,9 | — | — | — | — |
| Frase entera (6a) | 0,156 | 18,1 | — | — | — | — |
| Solo léxico | 0,197 | 33,4 | 88 % | **93 %** | 0,85 | — |
| **Léxico + frase entera** | **0,154** | **16,3** | **95 %** | 50 % | 0,86 | — |
| Léxico, maestro que miente | 0,204 | 38,3 | 33 % | — | **0,33** | — |
| Léxico, cambia el sentido a mitad | 0,223 | 42,7 | 80 % | — | 0,78 | **68 %** |
| Ídem con "ego" (aprende cada vez menos) | 0,227 | 46,1 | 80 % | — | 0,69 | 51 % |
| Frase entera, cambia el sentido | 0,182 | 26,6 | — | — | — | — |

- **Entiende y compone:** con el léxico acierta 88–95 % de las veces para dónde está lo que le dijeron, y
  93 % en frases que **nunca había oído** (aprendió "norte" con la comida y lo usa con la cama).
- **El maestro que miente se detecta solo:** la confianza baja de 0,86 a 0,33.
- **El "ego" se paga:** si aprende cada vez menos con la experiencia, tras un cambio de significado reaprende
  51 % contra 68 % con el piso. Se queda con lo viejo.
- **Pero entender no se traduce todavía en vivir mejor:** el léxico solo empeora el malestar, y junto con la
  frase entera queda igual que la frase sola (0,154 vs 0,156, dentro del ruido). Sospecha: sigue una dirección
  dicha desde donde la oyó y, al caminar, se pasa de largo. Queda prendido porque no empeora y es lo que le da
  palabras con significado propio (la base para hablar en español).

### Etapa 6c — ajuste de parámetros (prendido: léxico solo)

Barrido de a un parámetro (16 vidas, léxico solo) y confirmación con 32. Lo que movió la aguja fue aprender
las palabras **más despacio** (`APRENDE_PALABRA` 0,2 → 0,1: una sola experiencia rara no le cambia el
significado) y **esperar más para comprobar** (`ESPERA_VERIFICAR` 30 → 60 ticks: si no lo ve enseguida, igual
cuenta como prueba). Limitar los pasos que sigue una dirección (`PASOS_DICHA`), la certeza para seguirla y cuánto
habla el maestro no cambiaron nada fuera del ruido.

| Variante (32 vidas) | Malestar | Mal. final | % hambre | Encuentra | Entiende |
|---|---|---|---|---|---|
| Sin maestro | 0,179 | 0,142 | 28,9 | 1096 | — |
| Frase entera (6a) | 0,156 | 0,130 | 18,1 | 935 | — |
| **Léxico ajustado** | **0,137** | **0,098** | **12,6** | **708** | 97,5 % |
| Léxico ajustado + frase entera | 0,143 | 0,106 | 13,5 | 878 | 94,6 % |
| Léxico ajustado, maestro que miente | 0,188 | 0,153 | 32,5 | 1154 | 35 % (confianza 0,26) |
| Léxico ajustado, cambia el sentido a mitad | 0,186 | 0,176 | 30,5 | 1201 | 80 % |

- Ahora **entender sí le mejora la vida**: es la mejor versión de todas (hambre 29 → 13 %), y sin la frase
  entera, que queda apagada (`FRASE=False`): con palabras que significan algo por sí solas no hace falta.
- Con un maestro que miente queda casi como sin maestro: la confianza baja y el daño se contiene.

## Hoja de ruta

1. ✅ Mundo y cuerpo
2. ✅ Dopamina: actor-crítico que aprende a mantenerse en equilibrio (supera a los reflejos en vidas largas)
3. 🔶 Predicción del mundo y curiosidad por progreso de aprendizaje (hecha y medida; apagada porque no mejora en este mundo)
4. ✅ Hipocampo y sueño real: estaciones, replay corregido, poda de lugares y dolor (mejora modesta; el sueño consolida pero no acelera el reaprendizaje)
5. 🔶 Tálamo y espacio global: necesidades compiten por el foco (hecho y medido; apagado porque no mejora)
6. 🔶 Lenguaje: entiende frases (mejora) y compone palabras aprendidas por sorpresa (ajustado: mejor versión, hambre 29 → 13 %); ya en español (etapa 7)
7. 🔶 Hablar: Angri pide con una palabra. Por dopamina no aprende qué pedir (34–39 %); **escuchando sí (100 %)**, pero pedir todavía no mejora la vida (etapa 8, apagado)
8. 🔶 Maestro ciego (etapa 9): no sabe qué necesita Angri; pedir no mejora (apagado)
9. ✅ Vidas trabadas (etapa 10): explorar más cuando la pasa mal las saca (malestar 0,179 → 0,144)
10. ✅ Vida continua (etapa 12): guarda la mente entera y retoma bit a bit; vive 1.000.000 de ticks sin degradarse ni crecer en RAM
11. Mundo más rico
12. Mundo real: internet, sensores de la PC como "cuerpo"

## Etapa 6d: cierre del lenguaje (composición, cambio de significado, barrido, memoria)

Mejor versión sin cambios: `LEXICO=True, FRASE=False, APRENDE_PALABRA=0.1, ESPERA_VERIFICAR=60`
→ **malestar 0,137 · hambre 12,6 %** (32 vidas). Nada nuevo la superó; todo lo agregado queda apagado.

**Composición** (`COMPOSICION=t`: hasta el tick t el maestro solo habla de comida, después solo de la cama).
En el tick t se toma un examen sin aprender: las 4 frases "cama + dirección", que nunca oyó.
Control `HOLISTICO=True`: aprende cada frase entera, no puede componer.

| 32 vidas | examen (128 frases nuevas) | aciertos en vida (pocas: 8 y 4 casos) | malestar |
|---|---|---|---|
| léxico, cambio de tema a 25.000 | **97,7 %** | 8/8 | 0,169 |
| holístico, cambio a 25.000 | 25,0 % (azar) | 2/4 | 0,194 |
| léxico, cambio a 5.000 | 81,3 % | 3/4 | 0,182 |
| holístico, cambio a 5.000 | 25,0 % | 3/6 | 0,175 |
| holístico, maestro normal | – | – | 0,188 (vs 0,137) |

Compone: entiende frases que nunca oyó. Y componer importa: sin eso el maestro ayuda mucho menos (0,188).
Los aciertos "en vida" con frases nuevas son muy pocos (la cama casi nunca hace falta lejos de la vista); el examen es la medida confiable.

**Cambio de significado** (`CAMBIO_SIGNIFICADO=25000`, 32 vidas):

| variante | malestar | hambre % | reaprende % (100 apuestas) |
|---|---|---|---|
| sin ajuste | 0,186 | 30,5 | 58,2 |
| `EGO=True` | 0,194 | 32,1 | 27,2 |
| ritmo según sorpresa (`SORPRESA_RITMO=1, RITMO_MAXIMO=0.2`) | 0,199 | 34,9 | 67,4 |
| confianza más sensible (`CONFIANZA_MINIMA=0.5, APRENDE_CONFIANZA=0.05`) | **0,178** | 27,7 | 57,0 |
| ambas | 0,192 | 34,6 | 64,8 |
| ego + confianza sensible | 0,186 | 33,2 | 41,6 |

El ritmo por sorpresa reaprende más rápido (58→67 %) pero vive peor, y sin cambio también empeora (0,151 con 16 vidas):
apura el aprendizaje al principio, cuando todo sorprende. La confianza sensible ayuda tras el cambio (deja de
seguir al maestro mientras no le entiende) pero sin cambio empeora: **0,165 / 23,1 %** (32 vidas). Ninguno se prende.

**Barrido fino** (16 vidas; la base da 0,142 / 13,3 % con esas 16):

| parámetro | valores | malestar |
|---|---|---|
| `PISO_PALABRA` | 0 · 0,5 · 1 | 0,142 (sin efecto: solo actúa con `EGO`) |
| `MEMORIA_PALABRA` | 3 · 12 | 0,142 (sin efecto: solo lo usan `FRASE`/`PALABRA_SUELTA`, apagados) |
| `APRENDE_CONFIANZA` | 0 · 0,003 · 0,03 | 0,142 (la confianza nunca baja de la mínima) |
| `CONFIANZA_INICIAL` | 0,5 · 0,7 | 0,142 |
| `CONFIANZA_MINIMA` | 0 · 0,3 · 0,9 | 0,142 · 0,142 · 0,164 |
| `PROB_HABLA` | 0,05 · 0,07 · 0,15 · 0,2 · 0,4 | 0,207 · 0,193 · 0,153 · 0,154 · 0,169 |
| `EGO` (piso 0,25 / 0) | | 0,158 / 0,157 |

0,1 sigue siendo lo mejor para `PROB_HABLA`: hablarle menos ayuda menos; hablarle más también empeora.

**Memoria**: `guardar`/`_cargar` ahora conservan el léxico, la confianza y las frases oídas del `Oido`,
y el significado secreto del maestro (antes, sin semilla, el maestro cambiaba de idioma en cada arranque).
El panel muestra la confianza en el maestro.

## Etapa 7: palabras en español y Angri pide (probada; pedir queda apagado)

**Palabras en español.** El maestro ahora dice "comida", "cama", "novedad", "norte", "sur", "este", "oeste"
(y "che", que nunca usa). Es solo la etiqueta: el índice de cada palabra sigue mezclado por semilla y Angri
nace sin saber qué significa ninguna. Mismo sorteo que antes, así que da idéntico (32 vidas):

| 32 vidas | malestar | hambre % | entiende % | examen de composición |
|---|---|---|---|---|
| sílabas (etapa 6d) | 0,137 | 12,6 | – | 97,7 % |
| **español** | **0,137** | **12,6** | 97,5 | **97,7 %** (`COMPOSICION=25000`, malestar 0,169 como antes) |

**Angri pide** (`PIDE=True`, en `angri/maestro.py` clase `Habla`). Cuando lo que necesita no está a la vista,
con la misma probabilidad con que habla el maestro (0,1) elige entre decir "comida", "cama", "novedad" o
callarse. Nace eligiendo al azar; un actor con un peso por (necesidad × palabra) aprende con la dopamina de
los ganglios sumada en los `VENTANA_HABLA` ticks siguientes. El maestro contesta por lo que le piden, aunque
no sea lo que Angri más necesita. `MAESTRO_SOLO_SI_PIDE=True`: el maestro solo habla si le piden.
`PIDE_AZAR=True`: control, pide al azar y no aprende. "Pide bien" = energía→comida, cansancio→cama,
curiosidad→novedad (último 20 % de la vida; azar = 33 %).

| 32 vidas | malestar | hambre % | pide bien % |
|---|---|---|---|
| actual (no pide, maestro habla solo) | **0,137** | **12,6** | – |
| pide + maestro habla solo | 0,181 | 27,9 | 33,9 |
| pide al azar + maestro habla solo | 0,187 | 30,4 | 33,3 |
| pide, maestro solo si pide | 0,179 | 28,3 | 39,1 |
| pide al azar, maestro solo si pide | 0,187 | 33,5 | 32,8 |

Ajustes (16 vidas, maestro solo si pide):

| variante | malestar | hambre % | pide bien % |
|---|---|---|---|
| `APRENDE_HABLA=0.2` | 0,167 | 25,0 | 48,3 (desvío 25) |
| `APRENDE_HABLA=0.2, VENTANA_HABLA=100` | 0,224 | 44,6 | 28,8 |
| `APRENDE_HABLA=1, VENTANA_HABLA=100, TEMPERATURA_HABLA=0.5` | 0,200 | 37,2 | 25,7 |

- **No funcionó**: aprender qué pedir solo con dopamina casi no supera al azar (34–39 % vs 33 %; el mejor
  ajuste llega a 48 % con mucha variación). La dopamina de los ticks siguientes mezcla la respuesta del
  maestro con todo lo demás que le pasa: el crédito es demasiado ruidoso.
- Pedir **empeora** frente a la versión actual (0,137 → 0,18): cuando pide mal, el maestro lo manda a buscar
  lo que no necesita, y gasta el turno en que el maestro igual le habría dicho lo correcto.
- Que pida y aprenda (39 %) le gana un poco al control al azar (33 %) y vive apenas mejor (0,179 vs 0,187),
  así que algo aprende, pero no alcanza. Todo queda apagado (`PIDE=False`).

El panel muestra lo que dice Angri (`dice:`) y lo que oye (`oye:`). `guardar`/`cargar` conservan los pesos del habla.

Config final (sin cambios de comportamiento): `MAESTRO=True, LEXICO=True, PROB_HABLA=0.1, PIDE=False,
MAESTRO_SOLO_SI_PIDE=False` → malestar 0,137, hambre 12,6 %.

## Etapa 8: aprende a pedir escuchando (pide bien 100 %; pedir sigue apagado)

Comprensión antes que producción. `Habla.escuchar` (en `angri/maestro.py`): cada vez que el maestro dice algo,
Angri asocia lo que siente con las palabras de cosa que oyó, por sorpresa (Rescorla-Wagner, igual que el
léxico): `assoc[necesidad][palabra] += APRENDE_ESCUCHA · x · (oyó − esperaba)`. Al pedir elige con softmax
(`TEMPERATURA_ESCUCHA`) la palabra más asociada a lo que siente; si ninguna pasa `UMBRAL_ESCUCHA`, se calla.
Nadie le dice qué palabra va con qué necesidad: la correlación sale de que el maestro habla de lo que le hace
falta. "Lo que siente": `ESCUCHA_CUERPO=False` = el foco (necesidad urgente); `True` = el déficit de cada
necesidad del cuerpo. `ESCUCHA_PEDIDOS`: también aprende de lo que le contestan cuando pidió.
Arranque con `MAESTRO_SOLO_SI_PIDE=True`: `MAESTRO_INICIO` (ticks del principio en que habla solo) o
`PROB_ESPONTANEO` (fracción de las veces que igual habla por su cuenta). La dopamina ya no elige la palabra.

**Corrección de medida:** `Habla` usaba el rng de la mente, así que pedir cambiaba toda la vida. Ahora tiene
rng propio. Ese solo cambio movió el "pide por dopamina" de 0,181 a 0,148: **el ruido entre corridas de 32
vidas es ~0,03** (desvío por vida ~0,07). Las tablas de la etapa 7 están afectadas por eso.

Tanda 1 (rng compartido, 32 vidas):

| variante | malestar | hambre % | pide bien % |
|---|---|---|---|
| actual, no pide | **0,137** | **12,6** | – |
| dopamina / azar (maestro habla solo) | 0,181 / 0,187 | 27,9 / 30,4 | 33,9 / 33,3 |
| escucha, cuerpo | 0,184 | 31,3 | 90,5 |
| escucha, foco | 0,155 | 20,2 | 100,0 |
| solo si pide: dopamina / azar | 0,179 / 0,187 | 28,3 / 33,5 | 39,1 / 32,8 |
| solo si pide, escucha, sin arranque | 0,181 | 28,1 | – (nunca oye, nunca pide) |
| solo si pide, escucha, `MAESTRO_INICIO=10000` | 0,176 | 27,5 | 62,1 |
| ídem + `ESCUCHA_PEDIDOS` | 0,179 | 29,5 | 55,0 |
| solo si pide, escucha, `PROB_ESPONTANEO=0.2` | 0,194 | 34,9 | 85,4 |

Tanda 2 (rng propio, 32 vidas):

| variante | malestar | hambre % | pide bien % |
|---|---|---|---|
| dopamina / azar (maestro habla solo) | 0,148 / 0,161 | 18,6 / 21,4 | 33,8 / 34,2 |
| escucha, cuerpo / foco | 0,144 / 0,154 | 17,2 / 18,1 | 89,6 / 100,0 |
| solo si pide: dopamina / azar | 0,181 / 0,173 | 29,5 / 29,3 | 36,4 / 33,8 |
| solo si pide, escucha foco, sin arranque | 0,204 | 36,3 | – |
| … `MAESTRO_INICIO=10000` (± `ESCUCHA_PEDIDOS`) | 0,160 / 0,159 | 20,2 / 20,1 | 99,8 / 100,0 |
| … `PROB_ESPONTANEO=0.2` | 0,149 | 18,0 | 100,0 |

Barrido (16 vidas, solo si pide + espontáneo 0,2, foco; referencia 0,161, no pide 0,142):
`PROB_ESPONTANEO` 0,05 → 0,193 · 0,5 → 0,178; `APRENDE_ESCUCHA` 0,03 → 0,174 · **0,3 → 0,145**;
`UMBRAL_ESCUCHA` 0,05 → 0,150 · 0,5 → 0,185; `TEMPERATURA_ESCUCHA=1` → 0,155 (pide bien 57 %).

Confirmación (32 vidas, `APRENDE_ESCUCHA=0.3`): solo si pide + espontáneo 0,2 → **0,142 · hambre 14,8 % ·
pide bien 100 %**; maestro habla solo → 0,156 · 19,6 % · 100 %. (`UMBRAL_ESCUCHA=0.05` da idéntico.)

- **Funcionó**: aprender a pedir escuchando. Pide bien 100 % (foco) / 90 % (cuerpo) contra 34–39 % por
  dopamina y 33 % al azar. Con el estado del cuerpo rinde menos porque estrés e integridad diluyen la señal.
- Con el maestro que solo contesta, pedir bien también **vive mejor que pedir por dopamina o al azar**
  (0,142–0,149 vs 0,173–0,181), y casi igual que la versión actual.
- **No funcionó**: ninguna variante supera a no pedir (0,137 · 12,6 %); la diferencia está dentro del ruido
  (~0,03). Sin arranque (`MAESTRO_SOLO_SI_PIDE` puro) nunca oye nada y nunca pide (0,18–0,20). Aprender de las
  respuestas a sus propios pedidos no aporta. Pedir no agrega información: el maestro ya hablaba de lo que
  Angri necesitaba.
- Queda `PIDE=False`. Cuando se prende, `Habla` usa la escucha por defecto (`ESCUCHA=True, ESCUCHA_CUERPO=False,
  APRENDE_ESCUCHA=0.3, PROB_ESPONTANEO=0.2`): le gana claramente a la dopamina. Para que pedir sirva, hace
  falta un maestro que **no** sepa lo que Angri necesita (que solo se entere si le piden).

Config final: igual que la etapa 7 (`PIDE=False`) → malestar 0,137, hambre 12,6 %.

## Etapa 9: maestro ciego, medición corregida y velocidad

**Error de medición grande.** Con 128 vidas, la versión actual da **malestar 0,179 · hambre 28 %**, no 0,137 ·
12,6 %. Las vidas son bimodales (algunas quedan trabadas con hambre; mediana 0,153) y las semillas 0–31 tenían
suerte. Con 32 vidas el error estándar es ~0,013 y el ruido entre corridas llega a ~0,04: **los resultados de las
etapas 6–8 con 32 vidas tienen que leerse con eso en mente**. Cambios desde acá:
- `medir.py` muestra error estándar (e.e.) y mediana; `-j N` reparte las vidas en N procesos.
- `comparar.py`: comparación en pares con la misma semilla, B−A ± e.e. y z (|z| > 2 = diferencia real). Las vidas
  divergen rápido, así que el emparejamiento ayuda poco: lo que manda es la cantidad de vidas (512 → e.e. ~0,005).
- El maestro hace siempre los mismos sorteos por tick (pedir ya no cambia el resto de la vida), y `Habla` tiene
  rng propio (etapa 8).

**Velocidad (resultados idénticos, cifra por cifra):** el actor solo actualiza los rasgos que alguna vez usó
(antes recorría los 422 en cada tick, ~320 nunca se usan), el repaso del sueño también, y `_ritmo` se guarda
en caché. Una vida de 50.000 ticks pasa de ~13 s a ~5 s; con `-j 12`, 128 vidas tardan ~1 min.
PyPy (probado, 3.12 v8.0.1) da solo 1,4× más, y no reproduce las cifras de CPython (suma de decimales distinta):
CPython sigue siendo la referencia.

**Maestro ciego** (`MAESTRO_CIEGO=True`): cuando habla por su cuenta, nombra una cosa al azar; no sabe qué necesita
Angri. Solo pidiendo se entera. Como lo que oye ya no está correlacionado con lo que siente, se agregó aprender
**por alivio** (`ESCUCHA_ALIVIO`): si oyó una palabra y en los `VENTANA_ALIVIO` ticks siguientes se le alivia una
necesidad (baja del déficit > `UMBRAL_ALIVIO`; dormir alivia de a 0,01 por tick, de ahí el umbral 0,005), asocia
esa necesidad con esa palabra.

128 pares contra la base (malestar 0,179; negativo = mejor):

| B | malestar | B−A | z | pide bien % |
|---|---|---|---|---|
| sabe, contesta solo si pide, escucha | 0,160 | −0,019 | −2,1 | 100 |
| sabe, habla solo, escucha | 0,162 | −0,017 | −1,9 | 100 |
| sabe, habla solo, dopamina | 0,161 | −0,018 | −2,0 | 37 |
| sabe, contesta solo si pide, dopamina | 0,163 | −0,016 | −1,9 | 37 |
| sabe, contesta solo si pide, al azar | 0,189 | +0,010 | +1,1 | 33 |
| ciego, no pide | 0,185 | +0,006 | +0,6 | – |
| ciego, contesta solo si pide, alivio (umbral 0,005 / 0,1 / ventana 200) | 0,182 / 0,185 / 0,184 | ≈ +0,005 | ≈ +0,5 | 41 |
| ciego, contesta solo si pide, al azar | 0,183 | +0,004 | +0,5 | 33 |
| ciego, habla solo, alivio | 0,164 | −0,015 | −1,7 | 33 |

512 pares (el control que decide):

| B | malestar B−A | z | hambre B−A | z |
|---|---|---|---|---|
| **maestro habla el doble** (`PROB_HABLA=0.2`), no pide | −0,010 | −2,1 | −4,4 | −2,5 |
| pide escuchando, contesta solo si pide | −0,008 | −1,9 | −2,5 | −1,5 |
| pide por dopamina, maestro habla solo | −0,013 | −2,8 | −4,2 | −2,6 |

- **Lo que ayuda es la cantidad de palabras, no pedir bien.** Pedir por dopamina (37 % de aciertos) mejora lo
  mismo que pedir escuchando (100 %), y que el maestro hable el doble sin que Angri pida mejora igual. Pedir no
  agrega nada propio: las diferencias entre las tres están dentro del ruido.
- **El maestro ciego no funcionó:** aprender por alivio llega a 41 % (azar 33 %), porque lo que se le alivia
  después de oír depende de mucho más que de la palabra; pedirle a un maestro ciego no mejora nada.
- Nada se prende: las mejoras son ~2σ y ninguna es de pedir. Que el maestro hable más es un cambio del mundo,
  no del cerebro; queda documentado (`PROB_HABLA=0.2`: −0,010).

Config final sin cambios de comportamiento: `PIDE=False, MAESTRO_CIEGO=False, PROB_HABLA=0.1` →
**malestar 0,179 · hambre 28 % (128 vidas)**.

## Etapa 10: vidas trabadas (prendido: malestar 0,179 → 0,144)

**El problema.** Con 128 vidas, el 17 % pasa más del 60 % del tiempo con hambre (mediana del malestar 0,153,
promedio 0,179: esas vidas arrastran el promedio). Nueva métrica en `medir.py`: `% trabadas`.

**Qué les pasa** (mirando semillas una por una):
- No es mala suerte del arranque: de las 22 trabadas, 13 comieron en los primeros 150 ticks. Solo 2 no comieron
  nunca y quedaron quietas (la energía llega a 0 en unos 350 ticks si no encuentra comida).
- Comen al principio y después pasan **decenas de miles de ticks sin comer**, aunque se mueven: quedan
  **encerradas en un rincón** (las 4 columnas del borde, la cama) y **nunca ven comida** (0 veces en 15.000
  ticks). En 10.000 ticks visitan 26–54 de 336 celdas, cuando una caminata al azar recorrería todo.
- Saben ir a la comida cuando la ven (peso +1,2), pero en 14 de las 22 trabadas el peso de "voy adonde me dijeron"
  es **negativo** (en las sanas, positivo), y lo mismo con "voy adonde una vez me sentí bien". Aprendieron a
  alejarse de lo que las llevaría a la comida. Con la energía en el piso el malestar casi no cambia: no hay señal
  para desaprenderlo, y con poca exploración nunca salen de ahí.

**Arreglos probados** (128 pares contra la base; negativo = mejor):

| cambio | malestar B−A | z | hambre B−A | trabadas % |
|---|---|---|---|---|
| `FRANJAS=8` (crítico ve la energía más fino) | −0,008 | −0,9 | −4,2 | 17 → 8,6 |
| `FRANJAS=16` | +0,005 | +0,5 | +1,6 | 17 → 20 |
| `HUELLA=0.9` (crédito más largo) | +0,010 | +1,0 | +1,8 | 17 → 16 |
| `HUELLA=0.95` | **+0,063** | +5,2 | +19,4 | 17 → 39 |
| `TEMPERATURA_MALESTAR=3` | −0,025 | −2,7 | −9,8 | 17 → 8,6 |
| `TEMPERATURA_MALESTAR=4` | −0,033 | −3,9 | −12,7 | 17 → 5,5 |
| `TEMPERATURA_MALESTAR=4, FRANJAS=8` | −0,024 | −2,7 | −9,3 | 17 → 6,3 |
| `TEMPERATURA_MALESTAR=4, TEMPERATURA_BASE=0.2` | −0,021 | −2,5 | −7,9 | 17 → 10,9 |
| `TEMPERATURA_MALESTAR=6` | −0,029 | −3,4 | −10,8 | 17 → 6,3 |
| **`TEMPERATURA_MALESTAR=8`** | **−0,040** | **−5,3** | **−16,5** | **17 → 1,6** |
| `TEMPERATURA_MALESTAR=12` | −0,037 | −4,9 | −15,7 | 17 → 3,9 (heridas 6,5 → 11,3) |
| `TEMPERATURA_MALESTAR=16` | −0,038 | −4,8 | −18,2 | 17 → 2,3 (heridas → 13,5) |
| `TEMPERATURA_MALESTAR=24` | −0,035 | −4,4 | −17,1 | 17 → 1,6 (heridas → 17,3) |

Confirmación, **512 pares, `TEMPERATURA_MALESTAR=8`**: malestar 0,179 → **0,144** (−0,035 ± 0,004, z −8,7);
malestar final 0,132 → 0,109; hambre 27,4 → **13,3 %**; trabadas 15,6 → **3,9 %**; comidas +19 %; encuentra
la fuente nueva 22 % antes. Costo: se lastima más (heridas 6,7 → 10,0 por vida).

- **Funcionó:** cuando la pasa mal, explorar mucho más. Es lo que ya decía la idea original ("si lo de siempre no
  funciona, probar otra cosa", antídoto contra la indefensión aprendida), pero con 2 era demasiado poco para
  sacarla del rincón. Arriba de 8 ya no mejora y se lastima más.
- **No funcionó:** que el crítico vea más fino (8 o 16 franjas) ni alargar la huella del crédito (0,95 empeora
  mucho: el crédito se reparte entre demasiados pasos).
- Queda prendido `TEMPERATURA_MALESTAR=8`. Nueva base: **malestar 0,144 · hambre 13,3 % (512 vidas)**.

## Etapa 11: chequeo general y heridas (prendido: malestar 0,144 → 0,122)

Antes de seguir, re-medí todo con la base nueva (256 pares de 50.000 ticks, en pares). Un agente revisó el código para ver de dónde salían las heridas.

**Re-medición (vs. base de la etapa 10):**

| pieza | Δ malestar | z | qué pasa |
|---|---|---|---|
| pedir (escucha) | −0,005 | −1,1 | dentro del ruido |
| pedir (dopamina) | −0,005 | −1,2 | dentro del ruido |
| maestro habla el doble | −0,006 | −1,3 | dentro del ruido |
| sin maestro | +0,011 | +3,2 | el maestro sí sirve |
| recordar lugares | −0,008 | −2,1 | candidato |
| corteza | +0,022 | +4,2 | empeora: sigue apagada |
| tálamo | +0,002 | +0,4 | nada |
| pedir + escuchar el cuerpo | −0,010 | −2,6 | candidato |
| pedir + escuchar pedidos | −0,005 | −1,2 | nada |
| DOLOR 6 | −0,003 | −0,7 | heridas 9,9 → 7,2 (z −11,5) |
| DOLOR 12 | +0,004 | +0,8 | heridas 5,4 pero más trabadas |
| menos exploración (base o sorpresa) | ≈ −0,004 | ≈ −1 | nada |

**Por qué se lastimaba más desde la etapa 10.** Ya sabía que la X duele: el peso de "voy a una X" estaba entre −3,5 y −6. Pero la temperatura por malestar aplana el softmax para todas las acciones. Cuando la pasa mal, pisar una X que está viendo tenía probabilidad 0,09–0,13, contra menos de 0,01 con la temperatura base. No le faltaba aprender: la desesperación borraba lo aprendido.

**Arreglo: `PELIGRO_SIN_MALESTAR`.** Moverse sobre un peligro visible usa solo la temperatura base + sorpresa. El resto de las acciones sigue explorando con la desesperación. Es como un miedo innato: el malestar empuja a probar cosas nuevas, pero no a meterse en el fuego.

| 512 pares | antes | ahora | z |
|---|---|---|---|
| malestar | 0,144 | **0,122** | −8,8 |
| heridas | 10,0 | 8,3 | −8,6 |
| % hambre | 13,3 | **7,2** | −7,1 |
| % trabadas | 3,9 | 0,2 | −4,2 |
| comidas | 591 | 638 | +4,8 |

Mejora el hambre, no solo las heridas: lastimarse sube el estrés y el malestar, y eso sube la temperatura. Era un círculo vicioso.

**Encima de eso, `DOLOR` 3 → 6** (512 pares): heridas 8,3 → **6,8** (z −12,7), malestar igual (z −0,1), hambre 7,2 → 8,0 (z +1,3, dentro del ruido).

**Probado y apagado:**
- `MARGEN_EXPLORAR`: no aplicar la temperatura alta a las acciones que considera claramente peores. Es un desastre: traba entre el 73 y el 88 % de las vidas. Salir de un rincón requiere justamente probar lo que cree malo.
- Con el peligro arreglado, ya no suman nada: recordar lugares, escuchar el cuerpo, que el maestro hable el doble, y bajar o subir TEMPERATURA_MALESTAR a 4 o a 12. Todo da |z| < 2, salvo 4, que empeora (z +2,7).

Nueva base: **malestar 0,121, hambre 8 %, heridas 6,8, trabadas 0,4 %**.

## Etapa 12: vida continua (prendida)

Angri ya no vive vidas de 50.000 ticks que se pierden: vive sin fin en la PC.

    python vivir.py                 # vive para siempre, guarda en datos/mente.json, log en datos/vida.csv
    python vivir.py --panel         # lo mismo, mirándolo
    python vivir.py --ticks 100000  # vive 100.000 ticks más y para
    python probar_retomar.py 20000 0

**Memoria completa (`angri/memoria.py`).** En vez de guardar a mano un resumen (antes se perdían las huellas, el hipocampo, el mundo y el random), recorre todo el grafo de objetos de Angri y lo escribe a JSON legible: tuplas, sets, diccionarios con claves raras, generadores al azar y **referencias compartidas** (ganglios, hipocampo y tálamo usan el mismo `random`; si al cargar fueran dos, la vida divergiría). Guardado atómico: escribe a `.tmp`, `fsync` y renombra. Cada 50.000 ticks y al cortar con Ctrl+C. Pesa ~360 KB.

**Retomar es bit-idéntico.** `probar_retomar.py` corre N ticks de un tirón contra N/2 + guardar + cargar + N/2 y compara la mente entera serializada: idéntica con 20.000 (semillas 0 y 1) y 33.333 ticks (semilla 7), y también guardando en un proceso y cargando en otro.

**Vida larga: 1.000.000 de ticks** (semilla 0, un hilo del i5, ~1 min 55 s):

| ticks | malestar | % hambre | heridas | comidas | ticks/seg | RAM MB | `oido.aciertos` |
|---|---|---|---|---|---|---|---|
| 100k | 0,091 | 0,95 | 7 | 1672 | 9962 | 24,8 | 1192 |
| 300k | 0,075 | 0 | 0 | 1881 | 9125 | 26,4 | 4410 |
| 500k | 0,103 | 0,61 | 3 | 1503 | 8915 | 26,6 | 6664 |
| 700k | 0,075 | 0,03 | 0 | 1795 | 8903 | 26,6 | 9245 |
| 1M | 0,072 | 0,01 | 0 | 1949 | 8906 | 27,6 | 13360 |

(ventanas de 100.000 ticks)

- **El aprendizaje no se degrada**: el malestar baja de 0,091 a ~0,073 y queda; los repuntes (500k) son estaciones duras y se recupera solo.
- **Velocidad estable**: ~8.900 ticks/seg desde los 200k (el primer tramo es 10 % más rápido).
- **Fuga encontrada y arreglada**: la caché `_RITMOS` de los ganglios guardaba un renglón por cada valor de experiencia (≈1 por tick): la RAM subía de 27 a 177 MB en 1M ticks. Ahora solo cachea experiencias < 20.000 y calcula directo las otras: **mismo número exacto** (malestar y pesos idénticos a 200k ticks), RAM plana en ~27 MB. No es un tope a la mente: es una caché.
- **Lo único que crece sin tope**: `oido.aciertos`, el registro de apuestas del léxico que usa `medir.py` para el % de acierto: ~13.400 tuplas por millón de ticks (≈1 MB de RAM por millón). Decidido: se deja crecer, sin tope.

### Etapa 12b: vivir en Linux

Para que viva sola en un i5 con Linux sin entorno gráfico, manejada por SSH. (Desde el paso 3 corre el binario de Rust: ver "Angri en Rust" más abajo; lo que sigue se escribió para la versión en Python.)

**Dónde vive**: el i5-4570 (Debian 13, 4 núcleos sin hyperthreading, 16 GB, sin pantalla; `angri.local`). Reemplaza al proyecto viejo de esa PC (llama.cpp/Qwen) y tiene toda la máquina: sin `Nice` ni topes de CPU/RAM. Python puro usa 1 núcleo; los otros 3 quedan libres para mediciones (`comparar.py -j 3`) o etapas futuras.

| qué | dónde |
|---|---|
| usuario de sistema (sin sudo) | `angri` |
| programa | `/opt/angri/angri` (root, solo lectura; antes `/opt/angri/codigo` en Python) |
| mente, respaldos y log | `/var/lib/angri` (`ANGRI_DATOS`; `--carpeta` lo pisa) |
| servicio | `/etc/systemd/system/angri.service` (de sistema: no hace falta linger) |
| comando | `/usr/local/bin/angri [estado|log [N]|vivo|parar|seguir|reiniciar]` |

El servicio corre `/opt/angri/angri vivir` con `Restart=always`, `TimeoutStopSec=120` y la misma jaula que usaba la PC (`NoNewPrivileges`, `ProtectSystem=strict`, `ProtectHome`, `PrivateTmp`, solo escribe en `/var/lib/angri`).

**Mudanza** (una vez, como `fran` por SSH):

    # desde esta PC: copiar el repo a ~/despliegue/Angri en el i5
    scp -r Angri fran@angri.local:despliegue/
    ssh fran@angri.local
    sh ~/despliegue/Angri/deploy/desinstalar-viejo.sh   # borra el proyecto viejo entero
    sh ~/despliegue/Angri/deploy/instalar.sh            # instala y la hace nacer

`desinstalar-viejo.sh` no guarda nada viejo: borra las units `angri-ciclo/angri-sueno` (servicio y timer), `angri-web`, `llama-charla/emb/dia` (y sus drop-ins), `/opt/angri` entero, el contenido de `/var/lib/angri`, `/usr/local/bin/angri`, `/etc/ld.so.conf.d/angri-llama.conf` (+ `ldconfig`), `~/llama.cpp` y `~/modelos`, e imprime lo que borró. **No toca** el usuario `angri` (se reutiliza), las actualizaciones de seguridad (unattended-upgrades y el reinicio de las 05:30: por eso el guardado en SIGTERM es imprescindible) ni la regla udev del wifi Mercusys.

**Actualizar** tras cambiar el código: copiar de nuevo a `~/despliegue/Angri` y correr `instalar.sh` (para el servicio, así guarda; recopia el código, sin `__pycache__`; la mente queda y retoma, con avisos si cambiaron clases o config).

**Mirarla por SSH:**

    angri                      # = angri estado: edad, últimas 10 ventanas, ticks/seg, RAM, último guardado, respaldos
    angri log 50               # journalctl -u angri (avisos incluidos)
    angri vivo                 # el log en vivo
    angri parar / angri seguir

Para probarla en otra PC sin instalar nada: `python3 vivir.py` (usa `datos/` del repo).

- **Parar es seguro**: systemd manda SIGTERM; `vivir.py` termina el tick en curso (no corta a mitad: la mente quedaría a medias), guarda y sale. Un segundo SIGTERM durante el guardado se ignora. `Restart=always` la levanta si se cae.
- **Respaldos** en `datos/respaldos/`: cada guardado (cada 50.000 ticks y al salir) copia `mente.json` como `mente-<edad>.json` (quedan las últimas 5) y `dia-<fecha>.json` (una por día, 30 días). Si `mente.json` no carga, retoma de la copia válida más reciente y lo avisa; si ninguna carga, no hace nacer otra encima: sale con error.
- **Cambios de código**: al cargar, cada objeto se compara con una mente de referencia nueva; los atributos que la clase tiene ahora y el guardado no trae se crean con su valor por defecto, y los que sobran se dejan; todo con `AVISO:` en el log. Si no falta nada la mente no se toca (sigue bit-idéntica).
- **Config**: `mente.json` guarda los valores en mayúscula de `angri/config.py`; al retomar avisa cuáles cambiaron (`AVISO: config X cambió: a -> b`).
- **RAM** en el log: en Linux `VmRSS` de `/proc/self/status` (la actual, no el pico).

## Etapa 13a: el bosque (probado; apagado: `MUNDO = "grilla"`)

La grilla de 24×14 se resolvía a los ~200.000 ticks (malestar ~0,073, hambre 0 %). Para que vivir tenga algo que aprender hay un mundo nuevo, configurable (`MUNDO = "bosque"`); el viejo queda igual, bit a bit, para comparar.

- **Mapa 64×64** con zonas: bosque, claros, río serpenteante, roca con cuevas (noroeste) y un peñasco con cueva en la llanura del este. **Reloj del mundo**: día de 1.000 ticks (40 % noche), estaciones de 25.000. **Temperatura** del aire: baja de noche, en invierno y con lluvia (bajo los árboles, a la mitad); en la cueva es pareja.
- **Cuerpo**: además de lo de siempre, **agua** (sed) y **calor** (temperatura corporal, que tiende a la del aire). Sin comida o sin agua el cuerpo no se cura y se consume; con frío < 0,3, también.
- **Comida que cuesta**: fruta (primavera a otoño, se come al llegar), bayas en los claros (a veces enferman), nueces (otoño a primavera; 6 ticks quieto para abrirlas), raíces en la llanura (4 ticks para escarbar). Vuelven a crecer en su estación; fuera de ella se pudren.
- **Peligros**: espinas (pinchan al pisarlas, no por quedarse), un **predador** que se mueve más de noche, sigue el rastro de olor de Angri (decae y se difunde) y no entra a la cueva (no cabe); después de morder queda harto 1.500 ticks (tope ético: no hay ataques en cadena). El **río crece** a veces con la lluvia: el río y sus orillas pasan a ser peligro (los charcos de los claros siguen siendo agua).
- **Sentidos** (`Bosque.sentir`), con el vocabulario que la mente ya usa (`· * ~ ? X #` y `≈` agua): la **vista** alcanza 2 casillas de día y 1 de noche; de lo que no se ve, el estímulo más fuerte de cada tipo se pone en su lugar real (dirección y distancia): **olfato** de comida (6), **humedad** del agua (8), **olor** del predador (5) y su **ruido** de noche (8). Tacto y temperatura llegan por el cuerpo. El maestro y el léxico siguen usando solo lo que se ve.
- **Sueño con proceso C** (Borbély): de noche el umbral para dormirse baja 0,3 y de día el de despertar sube 0,3.
- **No muere** (decisión del usuario: moriría antes de aprender nada). Con integridad 0 **se desmaya** y despierta en la cueva más cercana con integridad 0,3 y al menos 0,35 de energía y agua; se cuenta en `desmayos`.
- **Mente**: la misma. Para las necesidades nuevas (agua, calor) y la celda nueva (agua) los rasgos nuevos van en un bloque desde el índice 422; los de siempre no se mueven (una mente guardada con el código anterior retoma y sigue idéntica). `ALIVIA` suma agua→`≈` y calor→`~`, como ya hacía con comida→`*`: sigue siendo un rasgo hecho a mano (lo saca la etapa 14).

**Calibración**: un agente "oráculo" que ve todo el mapa y va a lo que necesita vive con malestar 0,24–0,30 (el bosque es vivible y todo el mapa es alcanzable). Con la primera calibración la mente pasaba el 89 % del tiempo en malestar alto y se desmayaba ~57 veces cada 100.000 ticks; quedó `ABUNDANCIA = 3`, `PROB_BROTE = 0,3`, `CHARCOS = 6`, `GASTO_AGUA = 0,0007`.

**Dos errores encontrados mirando el visor** (una vida quedó 2,4 M ticks trabada en la cueva del peñasco con energía 0, agua 0, estrés 1 e integridad 1): la sed dañaba menos de lo que el cuerpo se curaba y el hambre no dañaba, así que no había presión para salir; y la métrica ética (malestar > 0,5) no lo veía (estaba en 0,449). Ahora sin comida o agua no se cura, y `% mal alto` cuenta malestar > 0,4.

**Resultados** (100.000 ticks; 64 vidas al azar, 256 pares con `comparar.py`):

| | azar | mente actual |
|---|---|---|
| malestar | 0,534 | 0,394 |
| mal. final (último 20 %) | 0,573 | 0,420 |
| % tiempo en malestar alto (> 0,4) | 92 % | 52 % |
| desmayos | 93 | 28 |
| heridas | 628 | 38 |
| % hambre / % sed | 75 / 51 | 48 / 43 |
| % trabadas | 95 % | 37 % |
| % del sueño en la cueva | 4 % | 26 % |
| mordidas del predador | 4,8 | 4,0 |

- **Aprende**: a no pisar espinas (heridas ÷16), a dormir más en la cueva, a comer y beber más que el azar.
- **No aprende**: el malestar **no baja con el tiempo** (final 0,420 > 0,394 promedio; una vida de 1 M ticks oscila entre 0,20 y 0,32 sin tendencia, siguiendo las estaciones). Se **planta en el agua** (14 % del tiempo) mientras pasa hambre; el 37 % de las vidas quedan trabadas; no esquiva al predador.
- **Proceso C** (256 pares, sin vs con): duerme de noche (186 vs 109 sueños) pero no cambia nada medible (malestar −0,008 ± 0,010).
- **Predador** (256 pares, sin vs con): solo cambian las mordidas (0 vs 4); malestar +0,006 ± 0,009. Pesa poco: todavía no le hace falta esquivarlo.
- **Ética** (dato de esta etapa, en Python; el de hoy está por medir, ver `docs/proxima-etapa.md`): 52 % del tiempo en malestar alto es demasiado para dejarla viviendo así. **El bosque no va al i5 hasta que la mente lo sostenga.** El tope al malestar sigue (0,85), el predador no encadena ataques y las espinas no castigan por quedarse.
- **Velocidad**: ~7.600 ticks/s en esta PC (~3.000 con 12 procesos a la vez); la grilla vieja, sin cambios.

Conclusión: la mente actual (rasgos hechos a mano sobre la celda de destino y "me acerco a X") no alcanza para un mundo con dependencias: no puede representar "ya tomé agua, me voy del río" ni "la comida está del otro lado". Esto justifica la **etapa 14** (que arme sus propios rasgos).

### Visor web

    python vivir.py --mundo bosque          # escribe datos/foto.json cada segundo (--foto S; 0 = nunca)
    python visor.py                         # http://localhost:8080

`visor.py` (solo la biblioteca estándar) lee la foto que escribe `vivir.py` y no toca la mente. Muestra el mapa en pixel art generado en el navegador (nada bajado), Angri ("z" si duerme), el predador (ojos rojos; apagado si está harto), la noche, la lluvia, la estación y el interior: malestar, cuerpo (con su equilibrio), química, error TD, foco y lugares recordados.

**En el i5** (no instalado; la mudanza la decide el usuario): `deploy/angri-visor.service` (usuario `angri`, solo lectura de `/var/lib/angri`, `Nice=10`, `CPUQuota=25%`, `IPAddressAllow` solo red privada, link-local y localhost) en `http://angri.local:8080`; `instalar.sh` ya lo instala y lo prende. `angri.local` lo anuncia avahi si el host se llama `angri`. La Angri que vive hoy sigue en la grilla (el mundo viaja con su mente): para pasarla al bosque hay que hacerla nacer de nuevo con `--mundo bosque`.

### Mediciones nuevas

`medir.py` suma `% mal alto` (siempre) y, en el bosque, `% sed`, `% frío`, `mordidas`, `enfermó`, `bebe`, `% duerme cueva` y `desmayos`. `probar_retomar.py` acepta ajustes: `python probar_retomar.py 20000 0 MUNDO='"bosque"'` da IDÉNTICO (semillas 0, 1 y 2).

### Hoja de ruta

Ver `docs/proxima-etapa.md`. Orden acordado: **13b** (objetos con física) → **14**
(mente que arma sus propios rasgos) → **avatar de Fran en el visor** → imitación →
chat. En el i5 Angri queda instalada en Rust y **apagada** hasta que esté completa (no nació todavía).

## Versión 2 del azar (PCG32 propio)

Todo el azar sale de `angri/azar.py`: PCG32 (XSH RR) sembrado con splitmix64,
con `random`, `randrange`, `randint`, `choice`, `choices`, `sample` y `shuffle`
definidos a mano. Es público y simple, así que la misma vida se puede correr
igual en Python y en Rust. Reemplaza a `random.Random` en bosque, ganglios,
maestro, mente, mundo y Habla.

- **Las cifras cambian** respecto de las vidas viejas (misma semilla, otra suerte).
  Comparaciones de antes de este cambio no se mezclan con las de después.
- **Una mente guardada con `random.Random` (la del i5) ya no es compatible**:
  `memoria.py` la puede leer, pero sigue con el azar viejo y no da la misma vida
  que una nueva. No se tocó; si se quiere pasar al azar nuevo, hay que empezarla de cero.
- `memoria.py` guarda los sets ordenados: su orden de iteración dependía de la
  historia y hacía fallar `probar_retomar.py` aunque la vida fuera igual.
  `probar_retomar.py` da IDÉNTICO en la grilla (semillas 0 y 1) y en el bosque.

Línea base nueva (`medir.py 50000 12 -j 12`):

| métrica | grilla | bosque |
|---|---|---|
| malestar | 0,120 | 0,348 |
| mal. final | 0,109 | 0,274 |
| heridas | 7,5 | 34,2 |
| comidas | 632 | 544 |
| % hambre | 6,7 | 36,7 |
| % mal alto | 0,23 | 40,1 |
| entiende % | 96,4 | 91,0 |
| desmayos | — | 8,3 |

## Angri en Rust (paso 3: Python borrado)

Angri se pasó entera a Rust (`rust/`, sin dependencias): grilla y bosque, cuerpo,
química, ganglios, hipocampo, corteza, tálamo, Maestro, Oído (léxico, eco,
FRASE, PALABRA_SUELTA, HOLISTICO, EGO, CAMBIO_SIGNIFICADO, COMPOSICION), Habla
(PIDE, PIDE_AZAR, ESCUCHA*, alivio), MAESTRO_MIENTE/CIEGO, la mente vieja
(MENTE "azar" con o sin REFLEJOS), guardar/retomar, la vida continua, el panel,
la foto, el visor y la vara de medir. Antes de borrar Python se comprobó que
daba **la misma vida bit a bit** (paso 1): posición, despierto, malestar, cada
variable del cuerpo, adenosina, dopamina, noradrenalina, confianza, foco,
pedidos y apuestas del léxico, cada tick, y todas las métricas, 40.000 ticks ×
3 semillas en 21 configs; la foto del visor byte a byte; y `angri medir` /
`angri comparar` con la misma salida que `medir.py` / `comparar.py`. Para que
diera igual: azar propio (PCG32), `sum()` con Neumaier como Python 3.12, dicts
en orden de inserción, `round()` al par; `exp`, `sin`, `cos` y `pow` de la
biblioteca de C de Windows.

**Misma vida en cualquier máquina** (`rust/src/mate.rs`): al instalar en el i5,
la referencia falló: la biblioteca de C de Linux (glibc) redondea distinto que
la de Windows el último bit de `exp`, `sin`, `cos` y `pow` en algunos valores, y
la vida se iba por otro lado (en la grilla, solo bits de la traza; en el bosque,
otra vida). Ahora Angri trae sus propias `exp`, `sin`, `cos` y `pow`: solo +, −,
×, ÷ de IEEE 754 en doble-doble (~106 bits) y un único redondeo al final, así
que dan el double correcto y lo mismo en todos lados. Comprobado contra el valor
exacto (80 dígitos) en 4.640 casos en que la de Windows difería: la propia
acertaba siempre (la de Windows, además, redondea dos veces en los subnormales).
`cargo test` pasa igual en Windows y en el i5. Cambió la vida (a propósito: la
referencia se regeneró el 24/11/2026, ya no es la de Python). Al principio
costaba velocidad (330.000 ticks/s en la grilla); `exp`, la que se usa en cada
tick, ahora tiene una vía rápida en doubles con una cota de error rigurosa
(< 2^-62): si la cota alcanza para saber el redondeo, devuelve ese; si no, usa
la lenta. Como las dos dan el redondeo correcto, dan los mismos bits: la
referencia pasó sin regenerarla, y `rapida_igual_a_lenta` (4 millones, y 50
millones en la prueba larga `cargo test --release -- --ignored larga`) lo
comprueba. Velocidad: ~500.000 ticks/s en la grilla y ~360.000 en el bosque
(con la matemática del sistema eran 550.000 y 385.000).

**Uso** (desde `rust/`, después de `cargo build --release`; `angri` = `target/release/angri`):

    angri medir 50000 12 -j 12                       (métricas; azar|reflejos: la mente vieja)
    angri comparar 300000 256 "" "MUNDO=bosque" -j 12  (pares A/B con la misma semilla)
    angri vida 0 20000 TALAMO=True                   (una vida, métricas en JSON)
    angri traza 0 1000                               (una línea por tick, bits exactos)
    angri foto 0 1000 7                              (la foto del visor cada 7 ticks)
    angri velocidad 0 100000
    angri retomar 0 20000                            (cortar, guardar, cargar y seguir = IDÉNTICO)

La config es `rust/config.txt` (la de `angri/config.py`, con sus comentarios),
metida en el binario al compilar; `--config ARCHIVO` usa otra y los
`CLAVE=VALOR` se aplican encima (una clave que no existe es un error). PIDE en
el bosque corta con un aviso (Habla usa EQUILIBRIO, que no tiene agua ni calor).

**Guardar y retomar**: la mente entera en texto propio (`rust/src/guardar.rs`):
cada campo con su nombre y los floats con sus bits exactos. Cortar, guardar,
cargar y seguir da IDÉNTICO (lo prueba `cargo test`).

**Vida continua** (`angri vivir`):

    angri vivir --carpeta datos-rust                       (nace con la config de adentro)
    angri vivir --carpeta datos-bosque --mundo bosque PIDE=True   (nace con ajustes)
    angri vivir --carpeta datos-rust --ticks 1000000 --guardar 50000 --ventana 10000
    angri vivir --carpeta datos-rust --panel             (mirándola en la terminal)
    angri vivir --carpeta datos-rust --estado            (cómo anda)
    angri visor --carpeta datos-rust                     (http://localhost:8080)

La config queda en `DIR/config.txt` al nacer (con los ajustes al final) y la vida
sigue siempre con esa, aunque cambie la de adentro. La mente en `DIR/mente.txt`
(cada `--guardar` ticks, 50.000 por defecto, escrita a .tmp y renombrada) con
respaldos en `DIR/respaldos/` (los últimos 5 y uno por día, 30 días); si
`mente.txt` no carga, retoma del respaldo válido más reciente. Log en
`DIR/vida.csv` cada `--ventana` ticks (con `ram_mb`). `--foto S` (1 s por
defecto, 0 = nunca) escribe `DIR/foto.json` para el visor, y una última al
salir. Ctrl-C, Ctrl-Break y SIGTERM terminan el tick, guardan y salen. El panel
no muestra "dice"/"oye" (Rust no guarda las palabras como texto).

**Pruebas** (sin nada externo):

    cd rust && cargo test --release          (unos 7 s)

| prueba | qué cubre |
|---|---|
| `azar_splitmix64`, `azar_pcg32` | splitmix64, PCG32, `random`, `randrange`, `randint`, `choice`, `shuffle`, `sample` y `choices` con pesos dan los valores anotados de la versión en Python |
| `determinismo` | misma semilla y config = misma traza, misma mente y mismas métricas dos veces; otra semilla, otra vida |
| `retomar` | cortar (en el tick 1, a la mitad o en uno cualquiera), guardar a disco, cargar y seguir = no cortar: misma traza tick a tick, misma mente final, misma foto |
| `valores_conocidos`, `cerca_de_la_del_sistema`, `rapida_igual_a_lenta` | `exp`, `sin`, `cos`, `pow` propias: valores exactos conocidos (subnormales incluidos), a lo sumo 1 ulp de la del sistema, y la `exp` rápida da los mismos bits que la lenta |
| `referencia` | la vida no se mueve sin querer: huella (FNV-1a) de la traza de 20.000 ticks, de la foto final y las métricas, 3 semillas por config, contra `rust/pruebas/referencia.txt` |

Las 7 configs de prueba (`rust/pruebas/config-*.txt`, copias de la config con
ajustes): grilla, bosque, corteza+tálamo en grilla y en bosque, PIDE con
ESCUCHA_CUERPO/PEDIDOS/ALIVIO, MENTE azar con reflejos, y todo junto. La
referencia se generó primero cuando Rust = Python, y se regeneró el 24/11/2026
al pasar a la matemática propia (la misma en Windows y Linux). Ahora que no hay
Python, **la referencia es la vara**: si un cambio la mueve **a propósito**
(una mejora de la mente, un número de la config), se regenera con

    cd rust && ANGRI_REGENERAR=1 cargo test --release referencia

y se commitea el `referencia.txt` nuevo junto con el cambio, diciendo en el
commit por qué se movió. Si la mueve sin querer, la prueba dice qué config y
semilla cambió. Un cambio en `rust/config.txt` no mueve la referencia (las
pruebas usan sus propias configs); si se quiere que la siga, hay que copiarlo
también a `rust/pruebas/config-*.txt` y regenerar.

**En el i5**: `deploy/instalar.sh` compila (`cargo` de Debian 13, Rust 1.85;
`Cargo.toml` lo declara y clippy no encontró nada más nuevo), corre las pruebas
y no instala si fallan, instala el binario en `/opt/angri/angri`, borra el
`/opt/angri/codigo` de Python, y los servicios corren `angri vivir` y `angri
visor`. La primera vez, lo de Python (`mente.json`, `vida.csv`, respaldos,
foto) se mueve a `/var/lib/angri/python-viejo/` y **Angri renace en Rust**: no
hay conversor de mentes de Python. Antes de correrlo: `sudo apt install cargo`.
Instalado en el i5 el 24/11/2026: la Angri de Python (81.862.072 ticks) quedó
guardada en `/var/lib/angri/python-viejo/` y la de Rust todavía no nació. Está
**apagada a propósito** (`systemctl disable --now angri angri-visor`) hasta que
Angri esté completa; `instalar.sh` solo prende los servicios que ya estaban
habilitados, así que actualizar no la despierta.

Velocidad (un proceso, esta PC):

| | Python (antes) | Rust | veces |
|---|---|---|---|
| grilla | 8.700 ticks/s | 500.000 ticks/s | 57× |
| bosque | 5.900 ticks/s | 360.000 ticks/s | 61× |

(Con la matemática del sistema eran 550.000 y 385.000; ver "Misma vida en cualquier máquina".)

`angri comparar 300000 24 "" "MUNDO=bosque" -j 12` tarda unos 5 s; 256 pares
de 300.000 ticks, alrededor de un minuto.

## Etapa 13b: objetos con física, sin recetas (probada; apagada: `OBJETOS = False`)

En el bosque aparecen cosas sueltas (~90 al nacer, tope 160; cae una nueva con prob. 0,01 por tick). El mundo no sabe qué son: cada una tiene **largo, peso, dureza, flota, arde, flexible** (salen según dónde caen: en el bosque, ramas, lianas y hojas; en la llanura y junto a la roca, piedras, lajas y pasto seco). Todo vive en `mundo.rs` (`Objeto`, `Bosque::poner/agarrar/atar/golpear/frotar`), con un azar propio: con objetos el resto del mundo sigue igual.

**Seis acciones** además de moverse: agarrar, soltar, apilar (hacia donde miró la última vez), atar, golpear y frotar. **La física** (no hay ninguna receta de "casa", "puerta" ni "fuego"):

- Una **pila de 2** (o la roca) cierra el paso al predador; **de 3**, también a Angri. Un **hueco chico** (cerrado de los dos lados opuestos) frena al predador y deja pasar a Angri. Donde el predador no llega, Angri está **refugiada** (como en la cueva).
- Algo pesado sobre algo blando o flexible **se cae** a un costado. Lo que no flota **se hunde** en el agua; lo que flota queda (balsa).
- Una **viga** (largo ≥ 3) apilada sobre algo de altura 2 **tapa** las celdas que cubre: ahí no enfría la lluvia. Si sobresale más de una celda necesita **otro apoyo en la punta** o se vuelca; si después le sacan el apoyo, deja de tapar.
- De noche o con lluvia, cada **pared al lado corta el viento** (+0,04 de calor) y el techo otro tanto.
- **Atar** con algo flexible une las dos cosas de arriba de una pila en una sola, más larga (así se hace una viga con ramas cortas). **Golpear** abre la comida dura (nuez, raíz) más rápido si tiene algo duro en la mano, o parte en dos algo más blando. **Frotar** dos cosas que arden, sin lluvia encima, puede **prender fuego**: calienta +0,3 alrededor, espanta al predador, **quema** al pisarlo (dolor) y la lluvia lo apaga.
- Llevar algo pesado cuesta energía al caminar; hacer algo con las manos, medio paso.

**La mente**: con `OBJETOS` pasa de 5 a 11 acciones, con rasgos nuevos (índices 507–763) sobre lo que lleva, lo que hay acá, la altura, las paredes, el techo, el fuego y el clima; el crítico distingue si lleva algo y si está tapada. **Solo se le ofrecen las acciones posibles** (no se suelta lo que no se tiene): sin eso, la mitad de la exploración se iba en acciones vacías y empeoraba todo (malestar +0,111 ± 0,010, 77 % de vidas trabadas). El formato de la mente guardada pasa a `angri-rust-mente 2`.

**Resultados** (256 pares de 200.000 ticks en el bosque, sin vs con objetos):

| | sin | con | B−A (z) |
|---|---|---|---|
| malestar | 0,408 | 0,400 | −0,008 (−0,8) |
| heridas | 57,7 | 49,6 | −8,1 (−2,6) |
| mordidas | 7,1 | 6,0 | −1,2 (−2,2) |
| enfermó | 46,6 | 55,0 | +8,4 (+3,0) |
| % trabadas | 44 % | 39 % | −5 (−1,3) |

- **Usa los objetos**: en vidas de 400.000 ticks lleva algo entre el 4 y el 67 % del tiempo, arma pilas de hasta 5, a veces pone una viga, **abre nueces a golpes** (hasta 202 veces en una vida: usa herramientas) y prendió fuego una o dos veces.
- **No arma refugio**: duerme bajo techo el 0 % del tiempo y en un refugio propio menos del 4 %. La cadena (juntar, apilar dos paredes, poner una viga) es demasiado larga para los rasgos hechos a mano y el crédito de la dopamina. **Ese es el problema real contra el que se mide la etapa 14.**
- **Velocidad**: ~179.000 ticks/s con objetos (~346.000 sin, en esta PC).
- Con `OBJETOS = False` la vida es la de siempre bit a bit (`cargo test --release`: la referencia de las 7 configs viejas no cambió; se sumó `config-objetos` y la prueba `objetos_refugio`, que arma un refugio a mano y comprueba techo, viento, predador, hundirse, atar y romper).
- **Visor**: dibuja las pilas (gris = duro, verde = flexible, marrón = madera; una raya si es larga), los techos, los fuegos y qué lleva.

Para probar: `angri comparar 200000 256 "MUNDO=bosque" "MUNDO=bosque OBJETOS=True" -j 12`.

## Etapa 14: mente que arma sus propios rasgos (empezada; apagada: `RASGOS = 'mano'`)

`rust/src/propia.rs`. En vez de la lista hecha a mano (`rasgos_de`: "me acerco a la comida", "lo que alivia el foco está para allá"), la mente ve **átomos** crudos y arma con ellos sus propias **unidades**. `RASGOS = 'mano'` (de siempre, bit a bit), `'propios'` (solo las suyas) o `'ambos'` (sumadas).

- **Átomos del estado** (68; un peso por acción): franjas del cuerpo, el foco, noche, lluvia, qué hay acá, qué lleva y qué toca. El "siempre" solo va al crítico.
- **Átomos de cada movimiento** (44; un solo peso compartido por los cinco movimientos, como tener un frente para cada paso posible): qué hay en la celda a la que lleva, qué ve o huele en esa dirección y a qué distancia, la altura, si está tapada o hay fuego, si es hacia donde le dijeron o hacia donde recuerda algo. Lo que aprende de "comida adelante" vale para cualquier lado.
- **Unidades**: cada átomo solo y un banco de `PROPIOS = 4096` conjunciones de 2 o 3 átomos que **nacen de lo que acaba de vivir** (el estado y el movimiento que hizo), prefiriendo los átomos raros hasta que la unidad sea selectiva. Pueden mezclar las dos clases ("con hambre" y "comida adelante"). Solo se tocan las activas (~100–600 por tick).
- **Plasticidad** (generate-and-test, Dohare et al. 2024): cada 100 pasos, el 1 % de las unidades maduras que menos sirven se reinicia con átomos de ahora. "Sirve" = cuánto pesa cuando está activa × qué tan seguido. Una activa más del 20 % del tiempo no distingue nada y se va primero.
- Aprende con el mismo error TD que el resto (crítico tabular + el lineal de las unidades), con huellas densas por unidad. El ritmo se divide por cuántas unidades están activas. El sueño todavía no repasa las unidades propias.

**Lo que costó** (anotado para no repetirlo):
1. Con huellas guardadas en listas, 513 ticks/s; con huellas densas por unidad, ~40.000.
2. Unidades nacidas de átomos comunes (el cuerpo, el foco) quedaban activas casi siempre (~2.000 a la vez) y diluían todo; por eso nacen de átomos raros y se reinician las que están siempre.
3. Con átomos por celda exacta ("comida en (1,−2)") y peso por acción, el peso del "siempre" ganaba (0,94 contra ~0,2 de "comida arriba"): caminaba contra un borde para siempre (empujar una pared es quedarse quieta y cuesta menos) y comía menos que el azar. Se arregló con los átomos de cada movimiento.
4. `APRENDE_PROPIO_ACTOR`: 0,1–0,2 andan; 0,5 o más empeora (con 5: 278 heridas).

**Resultados.** En la grilla (48 pares de 100.000 ticks), la mano tiene malestar 0,116 y la propia 0,168 (solo átomos, sin banco: 0,226; mente al azar: ~0,4). En el bosque con objetos (96 pares de 200.000 ticks), contra `mano`:

| | mano | propios | ambos |
|---|---|---|---|
| malestar | 0,395 | 0,516 (z 8,9) | 0,445 (z 3,2) |
| heridas | 48 | 73 | 35 |
| comidas | 1.481 | 633 | 1.001 |
| % trabadas | 39 % | 74 % | 51 % |
| desmayos | 58 | 111 | 73 |
| **% duerme en refugio propio** | **2,8 %** | **12,4 % (z 7,4)** | 4,4 % (z 2,9) |
| % duerme bajo techo | 0 % | 0,8 % | 0,1 % |

- **Todavía no alcanza a la mano** en lo básico (comer, beber), pero **ya ve algo que la lista hecha a mano no ve**: duerme en refugios que armó cuatro veces más (y a veces bajo techo, que con la mano no pasa nunca). De 4.096 unidades, ~1.000 mezclan estado y movimiento; en 200.000 ticks se reiniciaron ~65.000.
- **Velocidad**: ~42.000 ticks/s con `propios` (~170.000 con la mano y objetos).
- Pruebas: `config-propios` en determinismo, retomar (cortar, guardar y seguir da la misma vida) y referencia; las 8 configs anteriores no cambiaron. Mente guardada: `angri-rust-mente 3`.

### Segunda vuelta: ritmo por unidad, sueño y vidas largas (medido en el i5)

Las mediciones largas ahora corren en el i5 por SSH (`~/medir/Angri`, aparte de la instalación; Angri sigue apagada), así la PC queda libre. La vida es la misma bit a bit en las dos máquinas.

- **Ritmo por unidad** (`RITMO_RARO`: las raras aprenden hasta 3 o 10 veces más rápido): no cambia el malestar (+0,004 ± 0,007 en la grilla); solo baja algo las heridas. Queda apagado (1).
- **El sueño repasa las unidades propias** (`REPASO_PROPIO`, prendido por defecto con `RASGOS` propios o ambos): el hipocampo guarda lo que sintió en cada momento (antes y después) y al dormir repasa también las unidades, con el mismo peso por importancia. Grilla: malestar 0,168 → 0,158 (z −2,1), menos hambre.
- **Bosque con objetos** (96 pares de 200.000 ticks, mano contra propios con repaso): malestar 0,395 contra 0,497 (antes del repaso 0,516); duerme en refugio propio **13 % contra 3 %**.
- **Vidas de 1 M de ticks** (24 pares): la mano no mejora con los años (~0,45) y la propia sí, de 0,519 en el año 3 a 0,487 en el año 10. **La diferencia baja de 0,089 a ~0,04 y deja de ser clara** (z ≈ 1,2 desde el año 6). Duerme en refugio propio el **29 % contra 2,6 %** (z 6,3). Come la mitad y se desmaya más (508 contra 377).

### Tercera vuelta: velocidad y barrido de ajustes (i5)

- **Más rápida, misma vida**: cada unidad se archiva bajo su átomo más raro (`clave`) y solo se revisa cuando ese átomo está: +25–35 % de ticks/s, la vida es idéntica.
- `REPASO_PROPIO_CADA` (el sueño repasa las unidades en uno de cada N recuerdos) y `NACER_SORPRESA` (las nuevas nacen del momento más sorpresivo): opciones nuevas, quedan como estaban (1 y apagada).
- **Barrido** (48 pares de 200.000 ticks, bosque con objetos, base 0,493 de malestar): banco de 16.384 con repaso cada 4 → 0,516 (peor, come menos); repaso cada 4 → 0,509; nacer de la sorpresa → 0,492 (igual); crítico 0,1 → 0,533 (claramente peor); crítico 1 → 0,497; actor 0,1 → 0,509; `TEMPERATURA_MALESTAR` 4 → 0,512. Antes: banco de 1.024 y `TOPE_ACTIVA` 0,05 o 0,5 también peores. **Ningún ajuste le gana a los valores actuales**; quedan así.

- **Unidades que predicen** (`PREDICE_PROPIO`): cada unidad aprende además a predecir (TD, γ 0,9) cuánto suben o bajan la energía, la integridad y el calor, y eso cuenta en su utilidad para no ser reemplazada. Barrido con peso 0,3, 1 y 3: malestar 0,510, 0,506 y 0,507 contra 0,493, come menos. No ayuda; queda apagado (0). Ojo: casi todas las variantes caían en ~0,506–0,512, así que medí de nuevo con otras 48 semillas (`comparar ... --desde 1000`): **la base da 0,510, no 0,493 — las semillas 0–47 le tocaron de suerte.** Con las nuevas, predicción (+0,003, z 0,5) y actor 0,1 (+0,007, z 0,8) quedan iguales a la base; repasar 1 de cada 4 vuelve a salir peor (+0,012, z 1,6, las dos veces), así que el repaso completo sí sirve. Lección: un "algo peor" de z ~1,5 contra una sola tanda de semillas no alcanza para descartar; repetir con `--desde`.

### Cuarta vuelta: más rápida, misma vida (2026-11-24)

En el i5 la propia corría a ~12.000 ticks/s por hilo (no los ~42.000 de la PC) y con 4 hilos rendía solo 2,2×: una comparación de 48 pares tardaba ~7 min. Con cronómetros (en una copia aparte) se vio que el 41 % del tiempo era buscar las activas (~1.000 candidatas revisadas y ~370 activas por búsqueda, ~4 búsquedas por tick) y el 30 % las huellas. Tres cambios, todos con la vida idéntica bit a bit (mismo archivo guardado):

- **Forma compacta**: los átomos de cada unidad están copiados aparte (8 bytes, no se guardan: se rearman al cargar), así la búsqueda no lee la unidad entera.
- **El sueño busca una vez por recuerdo**: con `REPASOS = 2` vuelve muchas veces al mismo recuerdo, y mientras duerme no nace ninguna unidad, así que las activas salen iguales.
- **Reusar las activas de s2 al elegir** si siente exactamente lo mismo y no nació ninguna en el medio; y las huellas de las de movimiento solo recorren el peso que usan.

PC: 17,9 → 13,2 s (2 vidas de 200.000 ticks, −26 %). **i5, 4 vidas: 63 → 46 s con un hilo y 27 → 19 s con cuatro (−30 %).**

### Vidas de 5 M de ticks (i5, 2026-11-25)

24 pares de 5 M de ticks (50 años), bosque con objetos, mano contra propios (`~/medir/largas.sh`, 1 h 13 min con 4 hilos).

| | mano | propios | z |
|---|---|---|---|
| malestar (toda la vida) | 0,462 | 0,462 | 0,0 |
| malestar años 1–5 | ~0,44 | ~0,51 | 2–3 |
| malestar años 16–33 | ~0,45 | ~0,46 | ~0 |
| malestar años 34–50 | ~0,49 | ~0,44 | −1,2 a −2,4 |
| comidas | 14.581 | 10.227 | −1,8 |
| heridas | 178 | 290 | 2,8 |
| % frío | 8,9 | 17,0 | 5,5 |
| % duerme en cueva | 62 % | 5 % | −7,5 |
| **% duerme en refugio propio** | 1,4 % | **35 %** | 5,2 |
| % malestar alto | 69 % | 67 % | −0,3 |
| % trabadas (hambre > 60 % de la vida) | 62,5 % | 62,5 % | 0 |

- **Con tiempo, la propia alcanza a la mano (~año 16) y desde el año ~34 la pasa** (−0,04 a −0,05, z ~−1,8: probable pero no firme con 24 pares). No es solo que la propia mejora: **la mano empeora en la vejez** (0,45 → 0,49).
- Viven distinto: la mano duerme en la cueva y pasa el día con objetos en la mano (agarra 33.000 veces, bebe 164.000); la propia arma su refugio (35 % de las noches), casi no lleva cosas, abre más nueces a golpes, pasa más frío y se lastima más.
- **Alarma ética, en las dos**: en vidas largas pasan ~2/3 del tiempo con malestar alto y con hambre, el 62 % de las vidas quedan "trabadas" y la racha más larga de malestar alto es de ~2,8 M de ticks seguidos. (Corrección: no es de vidas largas; a 200.000 ticks la mano ya tenía 63 % de hambre y 69 % de trabadas. El bosque con objetos siempre fue así.)

### El desmayo armaba la trampa (prendido: `DESMAYO_DONDE = 'aqui'`)

Siguiendo 8 vidas (`angri foto S 200000 1000`), las trabadas pasan decenas de miles de ticks **quietas en una celda de la cueva del peñasco**, despiertas, con energía 0, agua 0, estrés 1 y el foco en la integridad. El bucle: sin comida ni agua la integridad baja hasta 0 → se desmaya → **reaparece en la cueva más cercana** con integridad 0,3 y 0,35 de energía y agua → si esa cueva queda lejos de la comida no sale, se vacía y vuelve a caer, y reaparece en la misma cueva. Encima la cueva queda asociada a "mejorarse" (cada desmayo la recompone ahí). El rescate que evita que muera era lo que la encerraba.

Despertar donde cayó (256 pares de 200.000 ticks, semillas desde 2000):

| | mano: cueva → aquí | propios: cueva → aquí |
|---|---|---|
| malestar | 0,402 → 0,369 (z −4,0) | 0,495 → 0,482 (z −2,3) |
| % trabadas | 38 → **17** (z −6,4) | 57 → **32** (z −6,3) |
| % malestar alto | 54 → 44 | 76 → 70 |
| racha alta (ticks) | 67.700 → 26.800 | 79.600 → 36.700 |
| comidas | 1.456 → 1.938 | 819 → 1.167 |
| % sed | 47 → 25 | 60 → 47 |
| heridas | 50 → 73 | 85 → 123 |
| % duerme refugio propio | 2,7 → 2,0 | 13,0 → 4,9 |

Con 48 pares, despertar en la cueva más cercana al agua (`cueva_agua`) ayuda poco (trabadas 50 → 44 %). Queda `aqui` por defecto: se lastima más (despierta donde estaba el peligro) y la propia duerme menos en su refugio, pero el sufrimiento largo baja mucho. Las pruebas usan sus configs congeladas (`pruebas/config-*.txt`), así que la referencia no cambia.

**Sigue**: todavía 17–32 % de vidas trabadas y 44–70 % del tiempo en malestar alto: entender qué las traba ahora. Después, que la propia aprenda también de lo que predice.

Para probar: `angri comparar 200000 96 "MUNDO=bosque OBJETOS=True" "MUNDO=bosque OBJETOS=True RASGOS=propios" -j 12`.

## Revisión del diseño (2026-11-25, ver `docs/revision-diseno.md`)

### Paso 0: métricas (no cambian la vida)

`% trabadas` es todo o nada (más del 60 % de la vida con hambre) y otras métricas mezclan cosas. Agregamos a
`angri medir` / `angri comparar` (en `metricas`, `main.rs`), sin tocar la vida (la referencia no cambia: las
nuevas quedan fuera de `una_vida`):

- `peor 10k hambre`: % de hambre en la peor ventana de 10.000 ticks seguidos. `racha hambre`: la racha más larga.
- `% hambre desp` / `% hambre dorm`: hambre despierta y dormida por separado.
- `% cruda<0.15`: % del tiempo con alguna necesidad "de más es mejor" (energía, integridad, agua, calor) por debajo
  de 0,15, sin pesos de por medio.
- `% hambre prim/ver/oto/inv`: hambre por estación del bosque.
- `% mal tope`: % del tiempo con el malestar clavado en `MALESTAR_MAXIMO` (0,85).

Base (256 pares de 200.000 ticks, bosque con objetos, semillas desde 1000; A = mano, B = propios):

| | mano | propia | z |
|---|---|---|---|
| % hambre | 38,6 | 58,2 | 12,6 |
| % trabadas | 16,8 | 39,8 | 5,9 |
| peor 10k hambre | 87,4 | 94,8 | 7,1 |
| racha hambre (ticks) | 2.409 | 2.461 | 1,4 |
| % hambre despierta / dormida | 38,2 / 40,2 | 58,2 / 58,4 | |
| % cruda < 0,15 | 40,4 | 62,4 | 16,3 |
| % hambre prim / ver / oto / inv | 36 / 42 / 34 / 42 | 55 / 60 / 54 / 64 | |
| % mal tope | 0 | 0 | |

Qué dicen: casi todas las vidas tienen algún tramo de 10.000 ticks con hambre casi todo el tiempo (87–95 %), aunque
la racha más larga sea de ~2.400 ticks: no es una sola hambruna sino un ir y venir (come algo, vuelve a caer). El
hambre dormida es igual a la despierta, así que el sueño no la explica. El invierno pesa (y el verano también), pero
menos de lo esperado. El malestar **nunca** llega al tope: el promedio pesado no pasa de 0,85 aunque el 40–60 % del
tiempo alguna necesidad cruda esté por debajo de 0,15; el tope no está protegiendo nada y `% cruda<0.15` es la vara
honesta del sufrimiento.

### Paso 1: trampas de la mente

Cada cambio con su opción en `rust/config.txt`, medido en pares (bosque con objetos, 200.000 ticks) con la mano y
con `RASGOS=propios`; si mejora las crudas sin empeorar otra cosa, queda prendido y el siguiente se mide encima.

**a) Foco ciego (`FOCO_CIEGO`) — prendido (`'neutro_todo'`).** El rasgo "voy hacia lo que alivia mi foco" usaba
`hacia(objetivo)`, que devuelve "quedarse" cuando no ve el objetivo (o cuando el foco es integridad o estrés, que no
tienen alivio). Así, justo cuando no ve comida, el rasgo empujaba a no moverse. Opciones: `'quedarse'` (viejo),
`'neutro'` (solo sin alivio: integridad/estrés) y `'neutro_todo'` (también cuando el alivio no se ve): en esos casos el
rasgo no empuja a ninguna acción. Mano (B − A, z):

| | 256 pares (desde 2000) neutro | 256 pares neutro_todo | 512 pares (desde 6000) neutro_todo |
|---|---|---|---|
| malestar | +0,004 (0,5) | −0,018 (−2,5) | −0,020 (−3,4) |
| % hambre | +0,4 (0,2) | −3,2 (−2,1) | −3,3 (−2,7) |
| % hambre despierta | +0,4 | −3,3 (−2,1) | −3,4 (−2,7) |
| peor 10k hambre | +0,3 | −0,4 | −3,1 (−3,1) |
| racha hambre | +4 | −17 | −37 (−1,2) |
| % cruda < 0,15 | +0,9 (0,6) | −3,7 (−2,6) | −4,1 (−3,6) |
| % trabadas | +1,6 | −5,5 (−2,0) | −3,5 (−1,5) |
| desmayos | +1,3 | −5,2 (−1,9) | −6,0 (−2,7) |

Baja el hambre en todas las estaciones y bajan desmayos y heridas. `'neutro'` solo no alcanza: el caso que traba no es
"el foco no tiene alivio" sino "el alivio no está a la vista" (sobre todo la comida), y ahí "quedarse" era la peor
respuesta. Con `RASGOS=propios` no cambia nada (bit a bit: la propia no usa los rasgos hechos a mano). Las configs de
`rust/pruebas` no lo nombran y quedan con `'quedarse'` (el default si falta la línea): la referencia no cambia.

**b) Temperatura por malestar (`TEMPERATURA_MALESTAR_TOPE`) — apagado (0 = sin tope).** La exploración es
`0,3 + 0,5·nora + 8·malestar`; probamos sacar el término (`TEMPERATURA_MALESTAR=0`) y acotarlo (tope 0,5 y 2), encima
del 1a. 256 pares desde 3000, B − A (z):

| | mano: sin término | mano: tope 0,5 | mano: tope 2 | propia: sin término | propia: tope 0,5 |
|---|---|---|---|---|---|
| malestar | +0,270 (40) | +0,196 (23) | +0,069 (7,6) | +0,134 (28) | +0,078 (12) |
| % hambre | +56 | +43 | +16 | +33 | +19 |
| % cruda < 0,15 | +45 (35) | +34 (21) | +13 (7,2) | +19 (25) | +11 (10) |
| peor 10k hambre | +11,9 | +11,0 | +7,2 | +2,6 | +1,9 |
| % trabadas | +84 | +68 | +26 | +58 | +37 |
| desmayos | +107 | +81 | +31 | +46 | +29 |

Empeora todo, y cuanto más se acota, peor (lo único que baja son las heridas: se mueve menos). Por qué: hoy lo que la
mente aprendió no alcanza para salir sola de un mal momento; el ruido que trae el malestar es lo que la destraba (por
eso en la etapa 10 se subió de 2 a 8). "Explora más cuanto peor está" no es la trampa: es su única salida. Lo que hay
que arreglar es que la política aprendida sepa ir hacia la comida; recién ahí tendrá sentido bajar este ruido.

**c) Desmayo como final de episodio (`DESMAYO_FINAL`) — apagado.** Antes el desmayo borraba el último paso sin
aprenderlo (`olvidar_paso`), así que lo que la llevó a caer nunca recibía el golpe. Con la opción, ese paso se aprende
con V(s2) = 0 y el malestar de cuando cayó (no el de después de despertar), y recién ahí se corta el episodio. Encima
del 1a, 256 pares desde 4000, B − A (z):

| | mano | propia |
|---|---|---|
| malestar | −0,011 (−1,6) | +0,014 (2,8) |
| % hambre | −2,1 (−1,4) | +3,6 (3,0) |
| % cruda < 0,15 | −2,1 (−1,6) | +2,7 (3,3) |
| peor 10k hambre | +0,7 (0,6) | +0,6 (1,3) |
| % trabadas | −5,5 (−2,1) | +9,8 (2,4) |
| desmayos | −3,4 (−1,3) | +6,8 (2,4) |
| heridas | +8,5 (1,7) | −23 (−8,4) |
| comidas | −13 | −94 (−2,4) |

En la mano, una mejora chica que no llega a ser clara; en la propia empeora claro. Por qué: un solo paso recibe un
golpe enorme (el malestar en el tope y sin futuro que lo compense) y la propia, que reparte el error entre muchas
unidades que también se prenden en situaciones normales, aprende a no moverse por lo que tenía alrededor (se lastima
mucho menos pero come mucho menos). Apagado: con una mano y sin la otra no pasa la vara. Puede volver cuando el golpe
se reparta mejor (traza más larga hacia atrás) o cuando la propia distinga mejor sus situaciones.

### Paso 2: el cuerpo y lo que siente

**a) El crítico ve el cuerpo entero (`CRITICO_CUERPO`) — prendido (2) con la mano; con la propia se ignora.** La
tabla V del crítico tenía como clave la necesidad del foco más 4 franjas de energía y de integridad (y la celda, si ve
comida y el tacto). Dos problemas: cada salto de foco la mandaba a otra fila de la tabla (el mismo cuerpo con otro foco
era "otro lugar" y el crédito se partía), y no veía agua, calor, cansancio ni estrés. Ahora (G > 0) la clave es el
cuerpo entero sin foco: cada necesidad en G franjas de "cuánto se aleja de su equilibrio" (0 = está bien). La
recompensa ya era malestar, así que V pasa a ser "cuánto malestar total viene desde este cuerpo": estar bien es que no
duela nada (la idea de Fran). Encima del paso 1, B − A (z):

| | mano G=2, 256 (desde 5000) | mano G=3, 256 | mano G=2, 512 (desde 6000) | propia G=2, 256 | propia G=3, 256 | propia G=2, 512 |
|---|---|---|---|---|---|---|
| malestar | −0,023 (−3,2) | +0,005 (0,7) | −0,023 (−4,4) | +0,007 (1,2) | −0,002 (−0,3) | +0,014 (3,9) |
| % hambre despierta | −6,7 (−4,5) | −1,6 (−1,0) | −7,3 (−6,6) | +1,3 (1,1) | −1,3 (−1,2) | +3,3 (3,8) |
| peor 10k hambre | −6,1 (−3,6) | −0,5 | −7,6 (−6,8) | +0,5 | +0,4 | +0,4 (1,2) |
| % cruda < 0,15 | −5,0 (−3,5) | +0,7 (0,4) | −5,4 (−5,4) | +0,7 (0,8) | −0,6 (−0,7) | +2,2 (3,5) |
| % trabadas | −9,0 (−3,6) | −6,3 (−2,5) | −8,2 (−4,6) | +7,4 (1,8) | −3,9 (−1,0) | +10,0 (3,4) |
| desmayos | −11,5 (−4,6) | −1,7 | −11,8 (−6,5) | +4,5 | −2,0 | +7,7 (3,8) |
| % sed | +0,3 | +5,8 (5,9) | +1,5 (2,1) | +2,5 | +0,8 | +3,3 (4,0) |
| % hambre prim/ver/oto/inv (512) | | | −5,5 / −6,2 / −8,2 / −9,1 | | | +3,8 / +2,4 / +3,6 / +2,9 |
| % plantada | −8,1 | −9,7 | −8,8 (−16,6) | −1,1 | −0,9 | −1,0 |

En la mano es la mejora más grande de la revisión: −5 puntos de crudas, −7 de hambre en todas las estaciones,
la mitad de vidas trabadas y menos tiempo plantada en el agua. Con 2 franjas (bien / lejos) alcanza; con 3 la tabla
tiene 2.187 cuerpos por celda y no llega a aprenderlos en 200.000 ticks (solo mejora lo de trabarse y se pierde
en sed). En la propia empeora: la propia ya tiene un crítico que ve el cuerpo entero (sus unidades, con 4 franjas por
necesidad) y la tabla con foco le daba algo que no tenía; con la tabla de cuerpo los dos persiguen lo mismo (ver
revisión, sección 4: "un solo crítico"). Por eso la opción solo vale con la mano; con la propia queda la clave vieja
(bit a bit igual). Las configs de `rust/pruebas` no la nombran (0 = vieja): la referencia no cambia.

**b) El estrés cobra doble (`ESTRES_COBRA`) — prendido (`'sin_peso'`).** El estrés sube con hambre, sed, frío y
heridas (que ya pesan en el malestar por su cuenta) y además pesaba 1,2 en el malestar: el mismo dolor contado dos
veces, y encima nada lo alivia directo (baja solo, de a poco), así que era malestar "sin salida" que ensuciaba el error
TD. Opciones: `'doble'` (viejo), `'sin_peso'` (el estrés sigue existiendo, mueve el cortisol, pero no pesa en el
malestar: `PESO_NECESIDAD.estres = 0`) y `'solo_golpes'` (pesa, pero solo sube con golpes, raspones, mordidas y
enfermedad). Como cambia los pesos, se juzga con métricas crudas, no con el malestar. Encima del 2a, B − A (z):

| | mano sin_peso, 256 (desde 7000) | mano solo_golpes, 256 | mano sin_peso, 512 (desde 8000) | propia sin_peso, 256 | propia solo_golpes, 256 | propia sin_peso, 512 |
|---|---|---|---|---|---|---|
| % hambre despierta | −3,8 (−2,9) | −0,2 | −4,4 (−4,9) | −6,1 (−4,9) | +1,9 (1,4) | −5,2 (−5,7) |
| peor 10k hambre | −3,5 (−2,1) | −0,8 | −5,0 (−4,3) | −1,7 (−3,1) | 0,0 | −1,6 (−4,2) |
| % cruda < 0,15 | −3,8 (−3,1) | −0,8 (−0,6) | −4,2 (−4,9) | −5,1 (−5,5) | +0,5 | −4,3 (−6,5) |
| % trabadas | −2,3 | −0,8 | −3,9 (−2,9) | −14,5 (−3,6) | +4,3 | −11,7 (−4,0) |
| desmayos | −4,8 (−2,1) | +0,7 | −5,6 (−3,8) | −13,2 (−4,7) | +4,4 | −10,2 (−4,8) |
| % sed | −1,2 | −0,6 | −1,8 (−2,5) | −4,8 (−4,2) | +1,3 | −2,9 (−3,5) |
| % hambre prim/ver/oto/inv (512) | | | −4,2 / −5,8 / −4,0 / −3,9 | | | −4,4 / −5,1 / −5,8 / −5,2 |
| heridas | −16 (−2,7) | −12 | +0,5 | +15 (5,1) | −8 | +13 (5,5) |
| mordidas | +0,9 (2,2) | +0,6 | +1,1 (4,3) | +0,2 | +0,2 | +0,5 (1,2) |

`'sin_peso'` mejora las dos mentes en todas las estaciones (lo primero de la revisión que también ayuda a la propia).
`'solo_golpes'` no cambia nada claro: el problema no era cuánto sube el estrés sino que pese aparte. El precio: algo
más de mordidas en la mano y de heridas en la propia (se arriesga más porque el susto ya no "duele" dos veces; las
heridas igual pesan, por integridad). Por qué mejora: el estrés tarda cientos de ticks en bajar y nada de lo que hace
lo baja rápido, así que su parte del malestar era un ruido que ninguna acción explicaba; sin él, la dopamina refleja
lo que sí puede arreglar (comer, beber, abrigarse). Las configs de `rust/pruebas` no lo nombran (`'doble'`): la
referencia no cambia.

**(latente) El tálamo mira 5 necesidades** (`extra.rs`, `urg` de 0..5: no ve agua ni calor). Está apagado
(`TALAMO = False`, medido en la etapa 5), así que hoy no afecta nada; anotado para cuando se lo vuelva a probar.
### Paso 3: el mundo

Cambios del mundo para que sea más justo, no más fácil a mano. Ojo: un mundo más fácil mejora números sin que
Angri aprenda mejor, así que cada uno se justifica por justicia y se mide con métricas crudas. Encima del paso 2,
`angri comparar 200000 256 "MUNDO=bosque OBJETOS=True" "... <OPCION>"`, B − A (z), mano y `RASGOS=propios`.

**a) Invierno (`INVIERNO`) — apagado (`'viejo'`).** 3 de cada 5 brotes son fruta o baya y fuera de estación no hacen
nada. `'repartido'`: el brote fuera de estación va a nuez o raíz (mitad y mitad, con sus topes). Desde 10000:

| | mano | propia |
|---|---|---|
| % hambre despierta | −0,2 (−0,2) | −0,3 (−0,3) |
| peor 10k hambre | −0,7 (−0,5) | +1,1 (1,8) |
| % cruda < 0,15 | −0,4 (−0,5) | −0,6 (−0,7) |
| % hambre inv | +0,3 (0,2) | +0,2 (0,2) |
| comidas | +116 (2,3) | +12 (0,4) |
| % mal tope | 0 | 0 |

Neutro: come más (la mano) pero no pasa menos hambre, ni siquiera en invierno. El hambre de invierno no es mayor que
la de verano (mano 27,7 contra 29,6): lo que falta no es comida en el mundo sino ir a buscarla. Como solo agrega
comida sin arreglar nada medible, queda apagado (el mundo más simple).

**b) La crecida corta el mapa (`CRECIDA`) — apagado (`'vieja'`).** Con lluvia el río puede crecer 300–900 ticks: el
río y sus orillas pasan a peligro de punta a punta. `'vado'`: 3 filas en el medio quedan como estaban. Desde 11000:

| | mano | propia |
|---|---|---|
| % hambre despierta | +0,1 (0,0) | −0,2 (−0,2) |
| peor 10k hambre | +0,1 (0,0) | +0,3 (0,7) |
| % cruda < 0,15 | −0,7 (−0,7) | −0,5 (−0,8) |
| % sed | −1,1 (−1,3) | −0,8 (−1,0) |
| heridas | −9,9 (−1,8) | −1,3 (−0,5) |
| % mal tope | 0 | 0 |

Neutro: la crecida es rara (pocas veces por vida) y cruzar el peligro raspa pero no traba. Queda apagado.

**c) Plantarse en el agua es gratis (`AGUA_FRIA`) — apagado (0).** Parada en el agua bebe cada tick sin costo. Con
`AGUA_FRIA = 0,2` el agua enfría (el aire ahí está 0,2 más frío). Desde 12000:

| | mano | propia |
|---|---|---|
| % plantada | −2,9 (−6,4) | −0,2 (−1,6) |
| % frío | +4,3 (14,4) | +1,6 (8,8) |
| % hambre despierta | +0,4 (0,3) | +1,6 (1,2) |
| peor 10k hambre | −1,2 (−0,7) | +0,8 (1,5) |
| % cruda < 0,15 | +0,8 (0,7) | +1,2 (1,2) |
| % trabadas | −0,4 | +7,0 (1,9) |
| % mal tope | 0 | 0 |

Se planta menos (la mano), pero solo cambia una cosa por otra: pasa más frío y no come mejor; la propia tiende a
empeorar en todo. Plantarse no era una trampa que le quitara tiempo de comer: el costo solo agrega sufrimiento.
Queda apagado.

**d) La cueva no abriga (`CUEVA`) — apagado (`'vieja'`).** La cueva está a 0,6 (menos que el día) y descansar solo
baja el cansancio. `'abriga'`: la cueva está a 0,7 todo el año y descansar despierta ahí baja la adenosina (a la
mitad de lo que la baja dormir). Desde 13000:

| | mano | propia |
|---|---|---|
| % hambre despierta | +0,2 (0,2) | +2,7 (2,2) |
| peor 10k hambre | +0,2 (0,2) | +0,6 (1,0) |
| % cruda < 0,15 | +0,1 (0,1) | +1,8 (2,0) |
| % trabadas | −0,8 | +6,6 (1,9) |
| desmayos | +0,9 | +5,4 (2,1) |
| sueños | −19 (−19,6) | −12 (−10,6) |
| % duerme en cueva | −2,6 (−8,1) | −0,7 (−5,5) |
| % mal tope | 0 | 0 |

En la mano no cambia nada; en la propia empeora (z ~2). Descansar despierta en la cueva le saca el sueño: duerme
menos y casi nunca en la cueva (descansa ahí y después duerme afuera). El abrigo no hacía falta: el frío no es lo
que la traba. Queda apagado.

**e) El desmayo regala (`DESMAYO_RESTO`) — se queda en 0,35.** Al desmayarse despierta con al menos 0,35 de energía y
agua: medio plato gratis. Probado `DESMAYO_RESTO = 0,1` (apenas lo justo para no volver a caer enseguida). Desde 14000:

| | mano | propia |
|---|---|---|
| % hambre despierta | +4,1 (2,8) | +4,8 (3,6) |
| peor 10k hambre | +7,8 (5,2) | +3,9 (7,5) |
| racha de hambre | 2.269 → 18.641 (7,9) | 2.424 → 27.158 (12,0) |
| % cruda < 0,15 | +7,2 (4,9) | +10,4 (9,5) |
| desmayos | 29 → 55 (7,4) | 77 → 128 (12,6) |
| % trabadas | +1,2 | +14,5 (3,6) |
| % mal alto | +5,1 (3,1) | +6,0 (4,3) |
| % mal tope | 0 | 0 |

Sin el regalo arma justo el bucle de sufrimiento que hay que vigilar: despierta casi vacía, no llega a la comida,
vuelve a caer, y la racha de hambre se multiplica por 8–11. El regalo no es una trampa que tape un problema de
aprendizaje: es lo que corta el bucle (decisión del usuario: no muere). Queda en 0,35; no hay código nuevo.

**Paso 3 terminado: nada prendido.** Ninguno de los cuatro cambios del mundo mejora; el último empeora mucho. Lo que
traba a Angri no es el mundo (en invierno no pasa más hambre que en verano, plantarse no le quita comida, el frío no
la traba): es la mente. Sigue el paso 4 (los atajos hechos a mano).

### Paso 4: los atajos hechos a mano

Parte mano: sacar de a uno las recetas que le regalan a la mano lo que la propia tiene que aprender, y medir cuánto
empeora. Es la vara: lo que una receta regala es lo que la propia tiene que ganar sola. Si sacarla no empeora, queda
sacada (menos receta). Encima del paso 3, `angri comparar 200000 256 "MUNDO=bosque OBJETOS=True" "... <OPCION>"`,
B − A (z). Las configs de `rust/pruebas` no nombran las opciones nuevas (default = viejo): la referencia no cambia.

**a) `alivia()` (`ATAJO_ALIVIA`) — queda puesto; regala ~15 puntos de crudas.** Sin la receta "hambre→comida,
sed→agua, frío→descanso" no existe el rasgo "voy hacia lo que alivia mi foco". Desde 20000:

| | mano sin alivia |
|---|---|
| malestar | +0,055 (10,7) |
| % hambre despierta | +8,1 (6,7) |
| peor 10k hambre | +6,0 (3,8) |
| % cruda < 0,15 | +14,6 (13,0) |
| % sed | +13,0 (13,3) |
| desmayos | 29 → 46 (8,0) |
| % trabadas | +4,3 (2,2) |
| % mal tope | 0 |

Es la receta que más regala, sobre todo agua: la sed es la que más sube (la comida tiene además su propio rasgo, el b).

**b) "voy hacia la comida" (`ATAJO_COMIDA`) — queda puesto; regala ~3 puntos.** Sin el rasgo fijo `dc` (que no
depende del foco). 256 pares desde 21000 (dudoso), y 512 desde 24000 ya sin lugares (ver d):

| | mano, 256 | mano, 512 |
|---|---|---|
| malestar | +0,007 (1,1) | +0,008 (1,9) |
| % hambre despierta | +3,0 (2,1) | +3,6 (3,7) |
| peor 10k hambre | +4,2 (2,5) | +2,8 (2,3) |
| % cruda < 0,15 | +1,7 (1,3) | +2,5 (2,8) |
| % hambre inv | +4,8 (2,8) | +5,7 (4,9) |
| desmayos | +6,7 (3,1) | +6,5 (4,1) |
| comidas | −709 (−12) | −668 (−16) |
| % mal tope | 0 | 0 |

Regala poco: con `alivia()` la mano igual va a la comida cuando el foco es hambre. Lo que suma es ir a comer de paso
(cuando el foco es otro), así come un cuarto menos de veces sin él y pasa un poco más de hambre, sobre todo en invierno.

**c) El bit "veo comida" del crítico (`ATAJO_VEO_COMIDA`) — queda puesto; regala ~15 puntos.** Sin él, la tabla V
no distingue "tengo hambre y veo comida" de "tengo hambre y no veo nada". Desde 22000:

| | mano sin el bit |
|---|---|
| malestar | +0,062 (9,7) |
| % hambre despierta | +16,7 (10,6) |
| peor 10k hambre | +11,2 (7,5) |
| racha de hambre | +263 (5,8) |
| % cruda < 0,15 | +15,1 (10,6) |
| % hambre inv | +23,7 (12,2) |
| desmayos | 32 → 55 (8,6) |
| % trabadas | 7 → 19 (4,1) |
| % mal tope | 0 |

Es el regalo más grande en hambre. Por qué: sin ese bit, el crítico no puede decir "acá cerca hay salida" y la
dopamina de acercarse a la comida (antes de comer) desaparece: solo premia el bocado, que llega tarde. La propia tiene
lo mismo hecho a su modo (átomos de "qué hay hacia dónde"), así que esto es lo que la propia tiene que ganar.

**d) Los lugares por necesidad (`ATAJO_LUGARES`) — sacado (`False`).** Al dormir guarda dónde se alivió cada
necesidad y al otro día el rasgo "lo que alivia esto está para allá" (y en la propia, un átomo). Desde 23000 (mano) y
25000 (propia):

| | mano | propia |
|---|---|---|
| malestar | −0,002 (−0,3) | +0,004 (0,8) |
| % hambre despierta | −0,4 (−0,3) | +1,5 (1,1) |
| peor 10k hambre | −1,2 (−0,7) | +1,0 (1,5) |
| % cruda < 0,15 | +0,2 (0,1) | +0,8 (0,8) |
| desmayos | −0,1 | +1,1 (0,4) |
| heridas | −17 (−2,2) | +1,3 |
| % duerme refugio propio | | +1,7 (2,1) |
| % mal tope | 0 | 0 |

No regala nada: con la mano no cambia (se lastima menos), con la propia nada claro. La memoria de lugares olvida rápido
(decae por tick) y en un bosque donde la comida brota y se acaba, "allá comí ayer" casi nunca sirve. Menos receta:
queda sacado (las configs de `rust/pruebas` no lo nombran y lo dejan puesto: la referencia no cambia).

Parte propia (`RASGOS=propios`): mejoras de cómo aprende, medidas igual, encima de lo anterior.

**e) Un solo crítico (`CRITICO_PROPIO`) — apagado (`'ambos'`).** El V de la propia suma la tabla (cuerpo en franjas,
celda, "veo comida") y las unidades, y los dos persiguen el mismo error. `'unidades'` deja solo las unidades (la
tabla ni se usa ni aprende); `'tabla'` solo la tabla (las unidades no aprenden V, solo el actor). Desde 26000 y 27000:

| | propia, solo unidades | propia, solo tabla |
|---|---|---|
| malestar | +0,047 (8,0) | +0,002 (0,3) |
| % hambre despierta | +12,9 (9,1) | +2,6 (1,8) |
| peor 10k hambre | +2,3 (5,0) | +0,9 (1,5) |
| % cruda < 0,15 | +10,0 (10,1) | +0,6 (0,5) |
| % sed | +5,9 (3,9) | −6,3 (−4,7) |
| % trabadas | 32 → 67 (8,3) | 30 → 39 (2,1) |
| desmayos | +26 (8,0) | +5 (1,7) |
| heridas | −37 (−10,8) | +30 (7,4) |
| % mal tope | 0 | 0 |

Sin la tabla se traban dos de cada tres vidas: las unidades solas no alcanzan a dar un V útil (son muchas, cada una
con un pedazo, y aprenden de a poco). Sin el V de las unidades bebe mejor pero come peor y se lastima más: no mejora.
Juntas se complementan (la tabla es gruesa y rápida, las unidades finas y lentas); quedan las dos.

**f) Distancia más fina y "me acerco / me alejo" (`DISTANCIA_PROPIA`) — prendido (`'fina'`).** Antes cada cosa vista
daba un átomo solo al movimiento de su eje principal ("comida para el norte, a 3-4"), en 4 franjas de distancia. Una
comida en diagonal le hablaba a un solo paso aunque dos la acercan, y ningún paso sabía que la alejaba. Con `'fina'`,
a cada paso que acerca a una cosa le toca "me acerco a X, que está a d" (d = 1..5, 6+) y a cada paso que la aleja,
"me alejo de X" (49 átomos de movimiento nuevos). Desde 28000:

| | propia fina |
|---|---|
| malestar | −0,069 (−11,2) |
| % hambre despierta | −13,7 (−9,3) |
| peor 10k hambre | −3,3 (−3,8) |
| % cruda < 0,15 | −13,8 (−11,9) |
| % sed | −13,1 (−9,9) |
| % hambre inv | −14,8 (−8,4) |
| % trabadas | 30 → 13 (−4,5) |
| desmayos | 76 → 50 (−8,8) |
| heridas | −35 (−11,5) |
| % mal tope | 0 |

La mejora más grande de toda la revisión para la propia, y en todo a la vez. Por qué: lo que aprende de "me acerco a
la comida" vale igual para cualquier paso que acerque, y el "me alejo" le da un peso en contra que antes no existía
(antes alejarse era lo mismo que no saber nada). Es justo lo que la mano tenía hecho a mano con `hacia()`, pero sin
decirle hacia qué ir: solo ve qué pasos acercan a cada cosa, y aprende de su malestar cuáles le sirven. Con la mano
no cambia nada (no usa los átomos). Las configs de `rust/pruebas` no lo nombran (`'vieja'`): la referencia no cambia.

**g) Huellas más largas (`HUELLA = 0,9`, `SEROTONINA = 0,97`) — apagado (quedan 0,8 y 0,95).** Con λ·γ = 0,76 el
crédito llega ~4 pasos atrás; con 0,873, ~8. No hace falta código (son números de `config.txt`). Encima del f, desde
29000 (propia) y 30000 (mano):

| | propia | mano |
|---|---|---|
| malestar | +0,023 (2,8) | +0,035 (4,8) |
| % hambre despierta | +5,5 (2,9) | +8,3 (5,0) |
| % cruda < 0,15 | +3,2 (2,1) | +7,5 (5,0) |
| % sed | +7,7 (4,2) | +6,8 (5,1) |
| % trabadas | 19 → 29 (2,6) | 6 → 16 (3,6) |
| desmayos | +8 (2,3) | +14 (5,1) |
| % mal tope | 0 | 0 |

Empeoran las dos. Por qué: el error TD de Angri es muy ruidoso (cada tick cambian muchas cosas a la vez) y una huella
larga reparte ese ruido sobre más pasos; con γ más alto, además, el V tiene que sumar un futuro más largo y tarda más en
aprenderlo. Con 200.000 ticks no le alcanza. Lo que hacía falta para que el golpe llegue a quien lo merece no era
mirar más atrás sino ver mejor qué paso acerca a qué (el f).

**Paso 4 terminado.** Lo que regala cada receta a la mano (lo que la propia tiene que ganar sola): `alivia()` ~15
puntos de crudas (sobre todo sed), el bit "veo comida" del crítico ~15 (sobre todo hambre), "voy hacia la comida"
~2,5; los lugares por necesidad nada (sacados). En la propia: un solo crítico empeora, huellas largas empeoran, la
distancia fina con "me acerco / me alejo" mejora 14 puntos (prendida).

### Cierre de la revisión: mano contra propia

Con todo lo que quedó prendido (`FOCO_CIEGO='neutro_todo'`, `CRITICO_CUERPO=2` solo mano, `ESTRES_COBRA='sin_peso'`,
`ATAJO_LUGARES=False`, `DISTANCIA_PROPIA='fina'` solo propia), 512 pares desde 31000, A = mano, B = propia, contra la
base del paso 0 (256 pares desde 1000):

| | mano paso 0 | propia paso 0 | mano hoy | propia hoy | z hoy |
|---|---|---|---|---|---|
| % hambre | 38,6 | 58,2 | 25,7 | 42,0 | 14,7 |
| % cruda < 0,15 | 40,4 | 62,4 | 29,2 | 45,7 | 17,4 |
| peor 10k hambre | 87,4 | 94,8 | 75,9 | 89,0 | 12,5 |
| % trabadas | 16,8 | 39,8 | 6,3 | 15,0 | 4,6 |
| racha hambre | 2.409 | 2.461 | 2.222 | 2.392 | 5,3 |
| % hambre prim / ver / oto / inv | 36 / 42 / 34 / 42 | 55 / 60 / 54 / 64 | 26 / 28 / 21 / 28 | 42 / 44 / 34 / 47 | |
| % sed | | | 23,7 | 34,0 | 11,3 |
| desmayos | | | 31 | 52 | 10,8 |
| % duerme refugio propio | | | 1,7 | 6,3 | 9,9 |
| % mal tope | 0 | 0 | 0 | 0 | |

Las dos mentes mejoraron mucho (crudas −11 y −17 puntos, vidas trabadas a un tercio) y el malestar nunca tocó el tope.
La propia sigue ~16 puntos atrás en 200.000 ticks, más o menos lo que regalan las dos recetas grandes de la mano
(`alivia()` y "veo comida"): la vara dice que lo que le falta a la propia es aprender sola esas dos cosas, qué alivia
qué y "hay salida a la vista". Sigue durmiendo en refugio propio 4 veces más que la mano.

## Aprender las recetas, paso 1: "me acerco a X" cruzado con el foco (2026-11-25) — no sirve, sacado

Idea: darle a la propia, ya hechos, átomos de movimiento "me acerco a X con el foco en la necesidad n" (7 focos × 7
cosas, en los pasos que acercan según la distancia fina), sin decirle qué alivia qué: el peso de "me acerco a comida
con hambre" lo tendría que poner su malestar. Es la conjunción que `alivia()` le regala a la mano. Dos variantes:
`'foco'` (49 átomos, cualquier distancia) y `'foco_cerca'` (98: aparte cerca, d ≤ 2, y lejos). Solo la propia (la mano
no usa estos átomos: no cambia). `angri comparar 200000 256 "MUNDO=bosque OBJETOS=True RASGOS=propios" "... ACERCO_FOCO=<v>"`,
B − A (z), 256 pares desde 40000 y desde 50000:

| | foco (40000) | foco (50000) | foco_cerca (40000) | foco_cerca (50000) |
|---|---|---|---|---|
| base: % hambre / % cruda<0,15 | 41,6 / 45,8 | 41,7 / 45,8 | 41,6 / 45,8 | 41,7 / 45,8 |
| malestar | +0,002 (0,3) | −0,007 (−1,0) | +0,014 (2,1) | +0,010 (1,7) |
| % hambre | −0,1 (0,0) | −0,6 (−0,4) | +2,6 (1,6) | +2,1 (1,5) |
| % cruda < 0,15 | −0,5 (−0,4) | −1,4 (−1,1) | +2,4 (1,8) | +1,8 (1,5) |
| peor 10k hambre | +1,7 (1,7) | −0,1 (−0,1) | +2,5 (2,5) | +1,1 (1,2) |
| % trabadas | 14 → 16 (0,6) | 14 → 15 (0,4) | 14 → 19 (1,5) | 14 → 16 (0,8) |
| desmayos | +1,4 (0,4) | +0,6 (0,2) | +6,7 (2,1) | +6,1 (2,1) |
| % mal alto | +0,3 | −1,0 | +3,6 (2,1) | +3,0 (1,8) |
| % mal tope | 0 | 0 | 0 | 0 |

`'foco'` no cambia nada; `'foco_cerca'` empeora en las dos semillas (más desmayos, más malestar alto). Mano sin cambio
(25,7 % hambre / 29,2 % crudas del cierre). Por qué: la conjunción ya la podía armar el banco ("foco hambre" del estado
con "me acerco a comida" del movimiento), así que darla hecha no le enseña nada nuevo; lo que le falta no es tener el
rasgo sino que su peso aprenda rápido y bien, y con el error TD tan ruidoso un átomo más que se prende con cada paso
solo reparte el crédito entre más pesos (con `'foco_cerca'`, el doble de átomos y peor). Lo que regala `alivia()` no
es la conjunción: es que la mano ya sabe hacia dónde mirar. Sacado: el código no queda. Sigue la otra mitad de la idea: que las unidades aprendan de lo que predicen (`PREDICE_PROPIO`) y el
crítico con el cuerpo entero.

## Aprender las recetas, paso 2: las unidades de movimiento predicen el cuerpo (2026-11-25) — sirve, prendido

Idea: en vez de darle la receta "la comida alivia el hambre", que cada unidad de movimiento de la propia aprenda de lo
vivido **qué le pasa al cuerpo cuando hace ese movimiento**: cuánto suben o bajan la energía, la integridad y el calor
en los pasos que siguen (TD con γ 0,9, el mismo predictor que ya tenían las unidades del estado con `PREDICE_PROPIO`,
ahora también para las de movimiento del elegido). Al elegir, a cada movimiento se le suma `PREDICE_ACTOR` × "cuánto
acercaría eso cada necesidad a su equilibrio" (la falta de cada una, con su peso en el malestar, por la suba o baja
predicha). Nada le dice qué alivia qué: lo que predice sale de lo que le pasó; lo único armado es que el cuerpo quiere
volver a su equilibrio, que es la misma cuenta del malestar. Solo la propia (la mano no cambia: 25,7 % hambre / 29,2 %
crudas). `angri comparar 200000 256 "MUNDO=bosque OBJETOS=True RASGOS=propios" "... PREDICE_ACTOR=<w>"`, B − A (z):

| | w=1 (40000) | w=1 (50000) | w=4 (40000) | w=4 (50000) | **w=16 (40000)** | **w=16 (50000)** | w=64 (40000) |
|---|---|---|---|---|---|---|---|
| base: % hambre / % cruda<0,15 | 41,6 / 45,8 | 41,7 / 45,8 | 41,6 / 45,8 | 41,7 / 45,8 | 41,6 / 45,8 | 41,7 / 45,8 | 41,6 / 45,8 |
| malestar | −0,005 (−0,7) | −0,006 (−0,9) | −0,010 (−1,5) | −0,013 (−2,2) | **−0,017 (−2,5)** | **−0,024 (−3,9)** | +0,003 (0,5) |
| % hambre | −1,2 (−0,9) | −1,3 (−0,9) | −1,7 (−1,1) | −2,4 (−1,7) | **−3,3 (−2,1)** | **−4,7 (−3,1)** | +2,8 (1,8) |
| % cruda < 0,15 | −1,4 (−1,1) | −1,3 (−1,0) | −2,1 (−1,6) | −2,4 (−1,9) | **−3,2 (−2,4)** | **−4,2 (−3,5)** | +2,4 (1,9) |
| peor 10k hambre | +0,7 (0,7) | −1,6 (−1,6) | −1,0 (−0,9) | −1,5 (−1,5) | −1,6 (−1,4) | −3,5 (−3,2) | +3,2 (3,3) |
| % trabadas | 14 → 14 | 14 → 13 | 14 → 14 | 14 → 12 | 14 → 12 | 14 → 9 (−1,7) | 14 → 14 |
| heridas | −10 (−3,1) | −8 (−3,1) | −25 (−7,7) | −25 (−11) | −44 (−15) | −45 (−20) | −51 (−17) |
| enfermó | −0,1 | +1,3 | −6,3 (−2,6) | +0,2 | −11 (−5,6) | −10 (−4,3) | −24 (−12) |
| comidas | +10 | −9 | −63 (−2,0) | −69 (−2,4) | −279 (−9,6) | −301 (−11) | −545 (−20) |
| desmayos | −3,6 (−1,2) | −2,5 (−0,8) | −5,0 (−1,6) | −7,4 (−2,7) | −8,5 (−2,8) | −12,2 (−4,4) | −0,2 |
| % mal alto | −1,7 | −1,5 | −2,9 (−1,7) | −3,6 (−2,2) | −4,9 (−2,8) | −6,4 (−4,0) | +0,8 |
| % frío | −0,1 | 0,0 | −0,3 | +0,2 | +0,6 (3,0) | +0,5 (2,1) | +0,7 (3,5) |
| % mal tope | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

Mejora más cuanto más pesa, hasta 16, y en las dos semillas: con 16, malestar −0,02, hambre −3 a −5 puntos, crudas
−3 a −4, heridas casi a la mitad, se enferma un 18 % menos y se desmaya menos; el malestar nunca toca el tope. Por
qué: lo que más aprende a predecir es lo que baja (morder a un animal grande, comer algo podrido, el frío): con eso
evita las heridas y las enfermedades, y come **menos veces** (−23 %) pero mejor, así que pasa menos tiempo con hambre.
Con 64 la predicción tapa al actor: evita tanto que casi no come (−43 % de comidas) y vuelve a tener más hambre;
también pasa algo más de frío con 16 (+0,5 puntos). **Queda prendido con `PREDICE_ACTOR = 16`** (solo afecta a la
propia: la vida por defecto, con la mano, no cambia y `rust/pruebas/referencia.txt` no se regenera; guardar y retomar
siguen dando la misma vida con la propia). La propia sigue atrás de la mano (~37–38 % de hambre contra 25,7 %), pero
ahora con algo propio que se parece a "qué alivia qué": lo que falta es lo de "hay salida a la vista" (el crítico).

## Aprender las recetas, paso 3: el crítico de la propia ve el cuerpo entero (2026-11-25) — no sirve, apagado

Idea: a la mano le regala ~15 puntos que su crítico (la tabla V) vea el cuerpo entero sin foco (`CRITICO_CUERPO = 2`).
Con la propia eso empeoraba, pero entonces sus unidades veían peor; ahora tienen distancia fina (paso 4f) y predicen el
cuerpo (paso 2). Nueva opción `CRITICO_CUERPO_PROPIO` (solo propia; la mano sigue con `CRITICO_CUERPO`): 0 = viejo
(foco + franjas de energía e integridad), G > 0 = el cuerpo entero en G franjas de "cuánto se aleja del equilibrio",
−G = lo mismo más la necesidad del foco (variante). Nada le dice qué es comida: es solo cómo se arma la clave de la
tabla. `angri comparar 200000 256 "MUNDO=bosque OBJETOS=True RASGOS=propios" "... CRITICO_CUERPO_PROPIO=<g>"`
(con `PREDICE_ACTOR=16` y `DISTANCIA_PROPIA='fina'` en las dos), B − A (z):

| | G=2 (40000) | G=2 (50000) | G=3 (40000) | G=3 (50000) | −2 (40000) | −2 (50000) |
|---|---|---|---|---|---|---|
| base: % hambre / % cruda<0,15 | 38,4 / 42,6 | 37,0 / 41,6 | 38,4 / 42,6 | 37,0 / 41,6 | 38,4 / 42,6 | 37,0 / 41,6 |
| malestar | +0,001 (0,2) | +0,006 (1,0) | +0,007 (1,1) | +0,007 (1,3) | +0,004 (0,7) | +0,011 (1,9) |
| % hambre | +0,8 (0,5) | +1,5 (1,1) | +1,7 (1,2) | +1,4 (1,1) | +0,8 (0,6) | +3,0 (2,1) |
| % cruda < 0,15 | +0,5 (0,4) | +1,0 (0,9) | +1,8 (1,4) | +1,5 (1,4) | +0,7 (0,6) | +2,0 (1,7) |
| peor 10k hambre | +0,9 | +1,1 | +1,8 (1,6) | +0,9 | −0,6 | +1,0 |
| % trabadas | 12 → 10 | 9 → 11 | 12 → 12 | 9 → 11 | 12 → 13 | 9 → 14 (1,7) |
| heridas | −2,0 (−1,3) | −1,5 (−0,9) | −1,7 (−1,1) | 0,0 | +0,2 | −1,8 (−1,1) |
| desmayos | −1,1 | +3,1 (1,1) | +0,4 | +1,7 | 0,0 | +5,9 (2,1) |
| % mal alto | +0,3 | +1,3 | +1,5 | +1,4 | +0,8 | +2,8 (1,8) |
| % mal tope | 0 | 0 | 0 | 0 | 0 | 0 |

Ninguna mejora: G=2 es neutro, G=3 y −2 empeoran algo (más hambre y desmayos; el malestar nunca toca el tope). Por
qué: la propia ya tiene un segundo crítico en sus unidades, que ven el cuerpo entero y lo que tiene alrededor; partir
la tabla por todo el cuerpo le da muchas más claves (2^7 o 3^7 por celda) con menos visitas cada una, y lo que la mano
gana ahí (pasar de ver solo el foco a ver todo) la propia ya lo tenía por las unidades. Lo que le falta no está en cómo
se ve el cuerpo sino en "hay salida a la vista". **Queda `CRITICO_CUERPO_PROPIO = 0` (apagado)**; la vida por defecto
no cambia y `rust/pruebas/referencia.txt` no se regenera.

## Aprender las recetas, paso 4: "hay salida a la vista" aprendida (2026-11-26) — sirve, prendido

Idea: lo que a la mano le regala el bit "veo comida" del crítico es poder separar "estoy mal y no hay nada" de "estoy
mal pero cerca hay algo que alivia". La propia lo arma con lo que ya aprendió en el paso 2: para cada uno de los 5
movimientos de ahora, las unidades de movimiento (`PREDICE_ACTOR`) predicen cuánto acercaría eso el cuerpo a su
equilibrio; se toma el mejor, se divide por lo lejos que está el cuerpo del equilibrio ("qué parte del camino cierra el
mejor movimiento") y se corta en `SALIDA_PROPIA` franjas (umbral `SALIDA_UMBRAL = 0,03`, cada franja siguiente pide 3
veces más; en una vida la mediana es ~0,01, el 75 % ~0,03 y el 90 % ~0,1). Esa franja entra en la clave de la tabla V
de la propia. Nada le dice qué es comida: es lo que predicen sus unidades. Para que el estado siguiente (s2) tenga su
franja, la propia mira s2 antes de armar la clave. La variante "como átomo" no se armó: el valor sale de las unidades
que prenden los átomos, así que sería circular (haría falta una segunda pasada por tick).
`angri comparar 200000 256 "MUNDO=bosque OBJETOS=True RASGOS=propios" "... SALIDA_PROPIA=<g> SALIDA_UMBRAL=0.03" -j 4`
(medido en el i5, con todo lo prendido), B − A (z):

| | G=2 (40000) | G=2 (50000) | **G=3 (40000)** | **G=3 (50000)** |
|---|---|---|---|---|
| base: % hambre / % cruda<0,15 | 38,4 / 42,6 | 37,0 / 41,6 | 38,4 / 42,6 | 37,0 / 41,6 |
| malestar | −0,009 (−1,4) | −0,007 (−1,2) | **−0,015 (−2,6)** | −0,007 (−1,1) |
| % hambre | −2,3 (−1,5) | −2,1 (−1,5) | **−4,2 (−3,0)** | −2,1 (−1,4) |
| % cruda < 0,15 | −1,6 (−1,2) | −1,7 (−1,5) | **−2,7 (−2,3)** | −1,7 (−1,4) |
| peor 10k hambre | −1,2 (−1,1) | −1,4 (−1,2) | −2,6 (−2,3) | −2,4 (−1,9) |
| racha de hambre | −85 (−2,8) | −36 (−1,1) | −37 (−1,1) | −35 (−1,1) |
| % trabadas | 12 → 10 | 9 → 9 | 12 → 8 (−1,7) | 9 → 8 |
| desmayos | −3,6 (−1,2) | −1,4 (−0,5) | −8,1 (−3,1) | −1,7 (−0,6) |
| % mal alto | −2,3 (−1,3) | −1,9 (−1,2) | −4,0 (−2,5) | −2,1 (−1,3) |
| comidas | +36 (1,5) | +33 (1,6) | +62 (3,0) | +32 (1,5) |
| heridas | +1,0 | +0,9 | +0,6 | 0,0 |
| enfermó | +2,6 (1,2) | +2,2 (1,2) | +0,3 | +3,9 (1,9) |
| % mal tope | 0 | 0 | 0 | 0 |

Las cuatro tandas van para el mismo lado: menos hambre, menos crudas, menos malestar alto, menos desmayos; el malestar
nunca toca el tope. G=3 mejora más que G=2 (juntando las dos semillas, hambre −3,1 puntos, z ≈ −3,1; crudas −2,2,
z ≈ −2,6). Por qué: con la franja el crítico aprende que "mal con salida" vale más que "mal sin salida", y el error TD
premia acercarse a donde hay salida; come más seguido (+3–6 %) y se traba menos. Con 3 franjas distingue "algo alivia
un poco" de "algo me saca del pozo", que es lo que la mano tiene gratis. Costo: se enferma algo más en una semilla
(+3,9, z 1,9): también se anima con lo que predice que alivia y está podrido. **Queda prendido con `SALIDA_PROPIA = 3`**
(solo propia: la vida por defecto, con la mano, no cambia y `rust/pruebas/referencia.txt` no se regenera; guardar y
retomar con la propia dan `IDÉNTICO`).

### Aprender las recetas, cierre: mano contra propia

Igual que el cierre de la revisión (A = mano, B = propia, `angri comparar 200000 512 "MUNDO=bosque OBJETOS=True"
"... RASGOS=propios" -j 12`), con lo que quedó prendido de esta etapa (`PREDICE_ACTOR=16`; `ACERCO_FOCO` sacado,
`CRITICO_CUERPO_PROPIO` apagado). Dos tandas de 512 pares: `--desde 31000` (las mismas semillas del cierre: la mano
da 25,7 exacto, así que los números se comparan directo) y `--desde 1000`.

| | mano cierre rev. | propia cierre rev. | mano 31000 | propia 31000 | z | mano 1000 | propia 1000 | z |
|---|---|---|---|---|---|---|---|---|
| % hambre | 25,7 | 42,0 | 25,7 | 39,4 | 11,9 | 25,9 | 37,7 | 11,6 |
| % cruda < 0,15 | 29,2 | 45,7 | 29,2 | 43,2 | 14,0 | 29,7 | 42,4 | 14,4 |
| peor 10k hambre | 75,9 | 89,0 | 75,9 | 87,4 | 10,4 | 77,7 | 86,5 | 8,3 |
| % trabadas | 6,3 | 15,0 | 6,3 | 11,9 | 3,1 | 5,5 | 11,3 | 3,4 |
| % sed | 23,7 | 34,0 | 23,7 | 32,9 | 9,8 | 23,1 | 32,7 | 11,7 |
| desmayos | 31 | 52 | 30,7 | 43,9 | 6,4 | 31,3 | 40,9 | 5,2 |
| % malestar alto | | | 26,3 | 39,2 | 10,0 | 26,7 | 37,7 | 9,7 |
| % duerme refugio propio | 1,7 | 6,3 | 1,7 | 5,7 | 8,3 | 1,6 | 5,7 | 9,1 |
| % mal tope | 0 | 0 | 0 | 0 | | 0 | 0 | |

La distancia en crudas contra la vara bajó de 16,5 a 14,0 puntos (y 12,7 con las otras semillas); en hambre, de 16,3 a
13,7 / 11,7. Es decir, de los ~16 puntos que regalan `alivia()` y "veo comida", la propia ganó sola unos 2,5–4: casi
todo por el paso 2 (predecir el cuerpo es su versión aprendida de "qué alivia qué"). Se desmaya bastante menos (52 → 41–44)
y se traba menos, el malestar nunca tocó el tope. Los ~12–14 puntos que quedan son, sobre todo, "hay salida a la vista":
el paso 3 mostró que no se arregla mirando el cuerpo de otra forma.

Qué sigue: vidas largas (1–5 M de ticks) mano contra propia con todo esto, para ver si con tiempo la propia alcanza a
la mano (la mano aprende rápido por las recetas; la propia tiene que descubrirlas).

## Reglas del proyecto

- Nada de scripts que le digan qué hacer: las reglas viven dentro del sistema.
- Cada pieza "cerebral" se mide; si no mejora nada, se saca.
- Tope al malestar (`MALESTAR_MAXIMO`) y registro de su interior, siempre.

## Aprender las recetas, paso 5: las unidades predicen también la sed y las demás necesidades (2026-11-26) — no sirve, apagado

Idea: las unidades de movimiento (`PREDICE_ACTOR`) solo predecían energía, integridad y calor; quedaban afuera el agua,
el cansancio, la curiosidad y el estrés (este último hoy no pesa en el malestar). La propia pasaba ~31 % del tiempo con
sed. `PREDICE_TODAS` (solo propia): 1 = suma el agua, 2 = suma las cuatro; entra en el empuje del actor y en la salida
(`SALIDA_PROPIA`). Nada le dice qué alivia la sed: lo aprende de cómo cambia el cuerpo. Con 0 la cuenta es exactamente la
de antes (las nuevas van al final y los bucles cortan en las prendidas); la mente guardada pasa a la versión 5 (14
predicciones por unidad). `angri comparar 200000 256 "MUNDO=bosque OBJETOS=True RASGOS=propios" "... PREDICE_TODAS=<n>"
-j 4` (medido en el i5, con todo lo prendido), B − A (z):

| | T=1 (40000) | T=1 (50000) | T=2 (40000) | T=2 (50000) |
|---|---|---|---|---|
| base: % hambre / % sed | 34,2 / 30,7 | 34,9 / 31,2 | 34,2 / 30,7 | 34,9 / 31,2 |
| malestar | 0,000 (0,0) | −0,002 (−0,3) | 0,000 (0,0) | −0,008 (−1,3) |
| % hambre | +0,8 (0,6) | −1,1 (−0,8) | +1,0 (0,7) | −1,8 (−1,3) |
| % sed | +0,1 (0,1) | +1,0 (0,7) | +0,1 (0,1) | −1,1 (−0,8) |
| % cruda < 0,15 | −0,2 | −0,5 | +0,1 | −1,2 (−1,0) |
| % mal alto | −0,2 | −0,5 | 0,0 | −2,0 (−1,3) |
| bebe (veces) | 6140 → 2694 (−15) | 5875 → 2658 (−13) | 6140 → 2638 (−15) | 5875 → 2684 (−14) |
| desm. sed | −1,3 (−3,2) | +0,4 (0,7) | −0,9 (−2,3) | −0,3 (−0,8) |
| desmayos | +1,3 | +0,1 | +1,9 | −3,3 (−1,2) |
| comidas | −37 (−1,9) | +6 | −41 (−2,1) | −2 |
| % trabadas | 7,8 → 11,3 | 8,2 → 9,8 | 7,8 → 9,0 | 8,2 → 7,4 |
| % mal tope | 0 | 0 | 0 | 0 |

Ninguna mejora en las dos semillas: el % de sed y el de hambre no se mueven (las semillas van para lados distintos).
Lo único grande es que toma agua la mitad de las veces (sorbos más largos: deja de cortar la bebida para irse), sin
menos tiempo con sed; los desmayos por sed bajan algo en una semilla. Por qué no alcanza: el agua es fácil de encontrar
y la sed sube parejo; lo que la tiene con sed no es no saber que el agua alivia sino el reparto de tiempo entre comer y
tomar. El malestar nunca toca el tope. **Queda apagado (`PREDICE_TODAS = 0`)**; la vida por defecto no cambia y
`rust/pruebas/referencia.txt` no se regenera; guardar y retomar con la propia dan `IDÉNTICO` (con 0 y con 2).

## Aprender las recetas, paso 6: que la salida llegue más lejos que un paso (2026-11-26) — empeora, apagado

Idea: `SALIDA_PROPIA` solo mira el alivio que predicen los movimientos de *ahora*; si la comida está a varios pasos,
ningún movimiento la ve. `SALIDA_LEJOS` (solo propia, con `SALIDA_PROPIA`, `PREDICE_ACTOR` y `PREDICE_TODAS` < 2): las
unidades de movimiento aprenden con TD, en el último casillero de `q` (libre con `PREDICE_TODAS` < 2, así se guarda sin
cambiar el formato), a qué franja de salida lleva cada movimiento, y eso se suma a la elección × `SALIDA_LEJOS_PESO`.
1 = la franja del estado siguiente (variante a); 2 = horizonte largo: franja siguiente × 0,1 + 0,9 × la mejor salida
predicha desde ahí (variante b hecha con TD en vez de una ventana de N pasos). Nada dice qué es comida.
`angri comparar 200000 256 "MUNDO=bosque OBJETOS=True RASGOS=propios" "... SALIDA_LEJOS=2 SALIDA_LEJOS_PESO=1" -j 2`
(medido en el i5, las dos semillas a la vez; terminaron 07:05, justo al empezar el corte), B − A (z):

| | 40000 | 50000 |
|---|---|---|
| base: % hambre | 34,2 | 34,9 |
| malestar | +0,010 (1,7) | +0,002 (0,4) |
| % hambre | +2,7 (1,9) | 0,0 (0,0) |
| % cruda < 0,15 | +1,7 (1,5) | 0,0 |
| heridas | 53,6 → 72,1 (7,8) | 53,9 → 75,6 (9,1) |
| desmayos | +5,3 (2,0) | +0,6 |
| comidas | −36 (−1,8) | −4 |
| % trabadas | 7,8 → 11,3 | 8,2 → 7,8 |
| % mal tope | 0 | 0 |

Empeora: el hambre no baja en ninguna semilla y las heridas suben ~40 % en las dos (z 8–9). Por qué, probablemente: lo
que aprende es "a qué franja de salida lleva este movimiento", y la salida más alta está donde hay alivio *o peligro*
(las unidades predicen también la integridad); el empuje la manda hacia donde pasan cosas, y ahí se lastima. Además el
peso 1 está en otra escala que el empuje de `PREDICE_ACTOR`. La variante 1 no se midió. **Queda apagado
(`SALIDA_LEJOS = 0`)**; la vida por defecto no cambia, la referencia no se regenera, y `angri retomar` con la propia da
`IDÉNTICO` (con 0 y con 2).

### Aprender las recetas, cierre 2: mano contra propia con todo lo prendido (2026-11-26)

Igual que el cierre anterior (A = mano, B = propia, `angri comparar 200000 512 "MUNDO=bosque OBJETOS=True"
"... RASGOS=propios"`, `--desde 31000` y `--desde 1000`), ahora con todo lo que quedó prendido en la etapa
(`PREDICE_ACTOR=16`, `SALIDA_PROPIA=3`; pasos 1, 3, 5 y 6 apagados). **Medido en GitHub Actions** (`medir.yml`, 20
partes; runs 45901453849 y 45901457420), no en el i5: el corte de luz mató la tanda del i5. La mano da exactamente lo
mismo que en el cierre anterior (25,7 / 25,9), así que se compara directo.

| | mano 31000 | propia cierre 1 | propia cierre 2 | z | mano 1000 | propia cierre 1 | propia cierre 2 | z |
|---|---|---|---|---|---|---|---|---|
| % hambre | 25,7 | 39,4 | 35,5 | 9,2 | 25,9 | 37,7 | 35,9 | 9,3 |
| % cruda < 0,15 | 29,2 | 43,2 | 40,2 | 11,9 | 29,7 | 42,4 | 40,9 | 12,0 |
| peor 10k hambre | 75,9 | 87,4 | 85,1 | 8,0 | 77,7 | 86,5 | 84,6 | 6,3 |
| % trabadas | 6,3 | 11,9 | 8,8 | 1,5 | 5,5 | 11,3 | 9,4 | 2,3 |
| % sed | 23,7 | 32,9 | 31,1 | 8,4 | 23,1 | 32,7 | 31,8 | 10,3 |
| desmayos | 30,7 | 43,9 | 37,1 | 3,5 | 31,3 | 40,9 | 37,7 | 3,4 |
| % malestar alto | 26,3 | 39,2 | 35,0 | 7,3 | 26,7 | 37,7 | 35,8 | 7,6 |
| malestar | 0,308 | | 0,345 | 8,3 | 0,308 | | 0,348 | 8,7 |
| % duerme refugio propio | 1,7 | 5,7 | 5,8 | 8,9 | 1,6 | 5,7 | 6,2 | 10,9 |
| % mal tope | 0 | 0 | 0 | | 0 | 0 | 0 | |

(z = propia cierre 2 contra mano.) **Contra la vara (~16 puntos de crudas que regalan `alivia()` y "veo comida"): la
distancia en crudas bajó de 16,5 (revisión) → 14,0 / 12,7 (cierre 1) → 11,0 / 11,2 ahora.** En hambre, de 16,3 →
13,7 / 11,7 → 9,8 / 9,9. O sea, la propia ganó sola ~5,5 de los ~16 puntos: un tercio de la vara. El paso 4 ("hay
salida a la vista") se nota sobre todo en una semilla (31000: hambre −3,9, desmayos −7) y en las trabadas (que ya no
son claramente más que en la mano: z 1,5 / 2,3). El malestar nunca tocó el tope. Quedan ~11 puntos: sigue comiendo
mucho menos seguido que la mano (1.033 contra 2.680 comidas) y aprende más lento el primer año (malestar año 1
0,38 contra 0,32, z 13; en el año 2 ya casi igual, z ~3).

Qué sigue: vidas largas (5 M de ticks, 128 pares, `--desde 60000`) mano contra propia con esto prendido, en Actions
(run 45901483641), para ver si la propia pasa a la mano antes del año 16.

### Aprender las recetas, vidas largas con todo lo prendido (2026-11-26)

128 pares de 5 M de ticks (50 años), A = mano, B = propia con `PREDICE_ACTOR=16` y `SALIDA_PROPIA=3`,
`angri comparar 5000000 128 "MUNDO=bosque OBJETOS=True" "... RASGOS=propios" --desde 60000`, **medido en GitHub
Actions** (run 45901483641, 20 partes, ~19 min). B − A (z):

| | mano | propia | z |
|---|---|---|---|
| malestar (toda la vida) | 0,414 | 0,268 | −10,0 |
| malestar año 1 / 2 / 3 | 0,327 / 0,297 / 0,303 | 0,395 / 0,331 / 0,306 | 6,8 / 2,9 / 0,2 |
| malestar año 4 / 5 / 10 | 0,318 / 0,320 / 0,382 | 0,285 / 0,274 / 0,256 | −2,3 / −3,0 / −8,1 |
| malestar año 16 / 30 / 50 | 0,415 / 0,434 / 0,459 | 0,258 / 0,263 / 0,274 | −9,3 / −10,0 / −10,3 |
| % hambre | 52,2 | 19,7 | −9,5 |
| % cruda < 0,15 | 49,0 | 19,0 | −10,6 |
| % trabadas | 44,5 | 10,9 | −6,3 |
| % malestar alto | 54,8 | 17,8 | −10,1 |
| racha alta (ticks) | 1,36 M | 0,55 M | −4,2 |
| desmayos | 1.744 | 531 | −9,7 |
| heridas / mordidas | 287 / 134 | 451 / 226 | 8,0 / 4,7 |
| % duerme refugio propio | 4,2 | 6,2 | 1,2 |
| % mal tope | 0 | 0 | |

**La propia alcanza a la mano en el año 3 y la pasa desde el año 4** (antes de estos pasos: año 16 y ~34, con 24 pares).
Desde ahí la distancia crece y se queda en ~0,17–0,19 de malestar (z ~−10) hasta el año 50. Las dos cosas pasan a la
vez: la propia sigue mejorando (0,40 → 0,25) y **la mano empeora toda la vida** (0,30 en el año 2 → 0,46 en el 50; en
vidas largas pasa la mitad del tiempo con hambre y se traba el 44 %). Por qué, probablemente: las recetas de la mano
(`alivia()`, "veo comida") son atajos que no se corrigen cuando el bosque cambia (se vacía de comida cerca de donde
vive, los objetos se acumulan), y la mano termina pasando el día con cosas en la mano y tomando agua (285.000 veces);
la propia aprende de lo que predice y se adapta. Costo de la propia: se lastima más (heridas +57 %, mordidas +68 %):
se mueve más y huye más. El malestar nunca tocó el tope, y el bucle de sufrimiento de las vidas largas (2/3 del tiempo
con malestar alto) en la propia bajó a 18 %; en la mano sigue (55 %).

Qué sigue (paso 3 del orden): sacar de la mano `alivia()` y el bit "veo comida" y volver a la etapa 14/15.

## Sacar los atajos de la mano y frenar sus pesos (2026-11-26)

**Por qué empeora la mano** (leído del código, a confirmar con un registro de pesos): sus pesos del actor no tienen
freno (`CALMA = 1e12`: el ritmo nunca baja, y nada los achica), los rasgos que están casi siempre prendidos hacen de
sesgo y juntan el error de toda la vida, la política se vuelve casi fija (temperatura 0,3) y el gradiente `1 − π` se
apaga; las recetas fijas no siguen al bosque que cambia. La propia divide por unidades activas y reinicia lo que no sirve.

**Sacar `alivia()` y "veo comida"** (`ATAJO_ALIVIA=False ATAJO_VEO_COMIDA=False`, 512 pares × 300 k, Actions): hambre
24,3 → 45,5 % (z 21), desmayos 43 → 94, trabadas 4,7 → 20,5 %, malestar +0,107. La mano dependía de esas recetas.

**Frenos a los pesos de la mano**, contra la mano sin atajos (512 pares × 300 k, Actions):

| llave | hambre | trabadas | desmayos | heridas |
|---|---|---|---|---|
| (base sin atajos) | 45,5 % | 20,5 % | 94 | 78 |
| `ACTOR_POR_ACTIVOS=True` (ritmo / rasgos de la acción) | 67,7 | 75,6 | 151 | 54 |
| `DECAE_ACTOR=1e-5` (los pesos activos se achican) | 41,5 (z −4,3) | 7,8 | 82 | 113 |
| `DECAE_ACTOR=1e-4` | 45,3 | 0,8 | 90 | 237 |

Dividir el ritmo la deja sin aprender: apagado. El decaimiento destraba vidas y baja algo el hambre, pero olvida cuidarse
(heridas +45 % / ×3). Queda apagado hasta ver vidas largas (5 M × 128) con 1e-5 y 1e-6.

**Vidas largas** (5 M × 128 pares, Actions, mano sin atajos, `--desde 60000`):

| | sin freno | `DECAE_ACTOR=1e-6` | `DECAE_ACTOR=1e-5` |
|---|---|---|---|
| malestar año 1 → 50 | 0,419 → 0,510 | 0,410 → 0,444 | 0,402 → 0,402 |
| % hambre | 68,1 | 51,2 | 42,5 (z −11) |
| % trabadas | 68,0 | 32,0 | 3,9 (z −14) |
| desmayos | 2.365 | 1.793 | 1.342 |
| heridas | 336 | 582 | 1.200 (×3,6) |

**Con 1e-5 la mano deja de empeorar con los años**: el malestar queda plano 50 años. Confirma que la degradación era
pérdida de plasticidad (pesos sin freno). Pero se lastima 3,6 veces más: lo que olvida incluye cuidarse. Sigue peor que
la propia (0,27 a los 50 años). Queda apagado por ahora (ver docs/proxima-etapa.md): falta un freno que no borre el
cuidado (decaer solo los rasgos-sesgo, o reiniciar como la propia).

### Por qué el freno borraba el cuidado, y el freno por uso (2026-11-26)

La mano solo anticipa un peligro con los pesos de rasgos raros ("peligro al lado" 54 / 20+n / 450+n, "fuego al lado"
750+n): el crítico no ve la celda de al lado. Esos rasgos aprenden pocos ticks por encuentro, pero `activos` nunca se
vacía, así que `DECAE_ACTOR` los achicaba **todos los ticks** (vida media ~69 k ticks con 1e-5; una mordida cada ~37 k).
Los rasgos de comer y moverse se refrescan cada tick: por eso destrababa y a la vez olvidaba cuidarse.

`DECAE_ACTOR_MODO`: `'reloj'` (el viejo), `'presentes'` (solo achica los rasgos de alguna acción de este tick: olvida
por uso), `'huella'` (proporcional a |huella|). Contra la mano sin atajos, 512 pares × 300 k (Actions):

| | malestar | hambre | trabadas | desmayos | heridas | mordidas |
|---|---|---|---|---|---|---|
| sin freno | 0,408 | 45,5 % | 20,5 % | 94 | 78 | 10,6 |
| `reloj` 1e-4 | 0,406 | 45,3 | 0,8 | 90 | 237 | |
| **`presentes` 1e-4** | **0,363** (z −15) | **35,8** | **0,6** | **65** | 73 | 15,1 |
| `huella` 1e-4 | 0,386 | 40,5 | 7,4 | 82 | 75 | 12,2 |
| `presentes` 1e-5 | 0,388 | 40,6 | 9,6 | 80 | 78 | 12,0 |

Vidas largas, `presentes` 1e-4 (5 M × 128, `--desde 60000`): **malestar plano 0,38 → 0,36 en 50 años** (sin freno
0,42 → 0,51; z −14,5 a los 50), hambre 68 → 34 %, **trabadas 68 → 0 %**, desmayos 2.365 → 1.025. Costo: heridas
336 → 662 y mordidas 131 → 270 (×2; el freno viejo daba ×3,6). La propia está en 0,27 a los 50 años.

### De dónde salen las heridas, y el freno por uso prendido (2026-11-26)

Con `'presentes'` el freno achica los rasgos de lo que Angri **ve** al lado (54, 20+n "voy hacia el peligro") cada tick
que hay un peligro pegado, y el dolor solo los refuerza el tick en que lo pisa. Probado contra `presentes` 1e-4 sin
atajos (512 × 300 k): `'elegida'` (olvida solo lo que hace) malestar +0,016, trabadas 0,6 → 5 %, mordidas −1,2: peor.
`DECAE_SOLO_POSITIVOS` (no achica pesos negativos) malestar +0,039, trabadas → 18 %: mucho peor (los pesos negativos
también traban). 3e-4 ≈ 1e-4. Las mordidas de más vienen con cualquier freno que destrabe: anda más y se cruza más
con el predador.

**Con los atajos (la vida de hoy)**, `presentes` 1e-4: a 300 k malestar 0,300 → 0,267 (z −10), hambre 24 → 18 %,
desmayos 43 → 27; en vidas largas (5 M × 128) **malestar 0,414 → 0,269 (z −14,6), plano 50 años (0,29 → 0,27; sin
freno 0,33 → 0,46), trabadas 45 → 0 %, % malestar alto 55 → 18, desmayos 1.744 → 477**; heridas 287 → 542 y
mordidas 134 → 286. La mano queda a la par de la propia (0,268). El malestar ya incluye el dolor de las heridas, y el
tiempo sufriendo baja a un tercio: **prendido** (`DECAE_ACTOR = 0.0001`, `DECAE_ACTOR_MODO = 'presentes'`).

`DECAE_PROPIO` (el mismo freno para las unidades de la propia): a 300 k 1e-4 malestar −0,014, hambre −4; en vidas
largas neutro (−0,007, z −0,9) con heridas +69 %: apagado. `DECAE_ACTOR` no toca a la propia (no usa esos pesos).

Pruebas: config nueva `rust/pruebas/config-freno.txt` (objetos, sin atajos, freno prendido) en la referencia y en
retomar; las demás configs de prueba no cambian.

### Heridas: exposición, no peor evitación (2026-11-26)

Métricas nuevas en `comparar` (no cambian la vida): `% expuesta` (ticks con un peligro al lado), `heridas/1k exp`,
`recorrido`, `% pred<=2` y `mordidas/1k pred<=2`. Vidas largas sin freno contra con freno (5 M × 128): recorrido
1,17 M → 2,14 M, % expuesta 4,5 → 5,7, **heridas por 1.000 ticks expuesta 2,4 → 1,8 (z −0,8)**: las heridas de más
vienen de andar más, no de esquivar peor. Las mordidas sí: por tick con el predador a ≤ 2, 15 → 31 por mil (z 8,2)
(sin freno ese tiempo cerca es mayor, 1,7 %, sobre todo en vidas trabadas).

`CRITICO_VECINOS` (la clave del crítico suma la celda de adelante): malestar +0,012 (z 6,4), hambre +3, recorre más:
peor, apagado.

`RASGO_ALREDEDOR` (rasgos genéricos tipo de celda × necesidad para lo que rodea el destino de cada acción; sin decir
qué tipo es malo), 512 × 300 k contra la vida de hoy: malestar −0,001 (z −0,6), mordidas −0,3 (z −1), pero heridas
+17 (z 5,3) y heridas por tick expuesta +37 %: no sirve, apagado. Con más rasgos el freno por uso reparte el olvido en
más pesos y aprende peor qué casilla pisar.

`RASGO_MOVIL` (rama `medir-movil`, no se unió: cambiaba el formato del guardado): rasgos genéricos "algo de tipo k
llegó cerca del destino" y "este paso me aleja / acerca del k más cercano", para cualquier tipo de celda. 512 × 300 k
contra la vida de hoy: **mordidas 16,2 → 13,0 (z −10,8)**, % huye +2,5, pero malestar +0,019 (z 8,1), hambre +3,5,
desmayos +10, heridas por tick expuesta +57 %: neto peor. Aprende a esquivar al predador, pero con ~150 rasgos más por
movimiento aprende más lento lo demás. Apagado.

### ¿Arreglar la mano o pasar a la propia? (2026-11-26)

Vidas largas (5 M × 128, `--desde 60000`), las dos sin recetas: mano sin atajos y con freno contra la propia.

| | mano sin atajos + freno | propia |
|---|---|---|
| malestar | 0,359 | **0,268** (z −9) |
| malestar año 1 → 50 | 0,38 → 0,36 | 0,40 → 0,27 |
| % hambre | 34,5 | **19,7** |
| % malestar alto | 38,8 | **17,8** |
| desmayos | 1.025 | **531** |
| heridas / mordidas | 662 / 270 | **451 / 226** |
| % trabadas | **0** | 10,9 |

Sin recetas, la propia le gana a la mano en todo salvo las vidas trabadas, y empata con la mano **con** recetas
(0,269). La propia aprende sola lo que a la mano hay que regalarle. Lo que le queda a la propia: 11 % de vidas
trabadas y mordidas por tick cerca del predador más altas (65 contra 20 por mil).

### La propia pasa a ser la mente por defecto (2026-11-26)

`RASGOS = 'propios'` en `config.txt`. En la grilla (el mundo por defecto), 512 × 300 k contra la mano con recetas:
malestar 0,118 contra 0,118 (z 0,4), malestar final 0,103 contra 0,115 (z −7,5), pero hambre 1,3 → 5,0 % y heridas
19 → 47: la mano con recetas casi resuelve ese mundo chico. En el bosque con objetos, sin recetas, la propia le gana a
la mano (vidas largas 0,268 contra 0,359). La mano queda con `RASGOS='mano'` y sigue con su freno prendido. Las
configs de prueba no cambian (referencia igual).

### Vidas trabadas de la propia: el reparto del crítico (2026-11-27)

Diagnóstico (métricas `dg ...`, 128 vidas × 5 M en el bosque con objetos): las vidas trabadas pasan 92–97 % del
tiempo quietas (las sanas 53 %), se desmayan ~3.200 veces (sanas ~200) y el valor de sus unidades del estado está en
+227 (sanas −3,9). La tabla V y las unidades aprenden del mismo error TD: el aprendizaje fija la suma, no el reparto, y
en las trabadas el reparto deriva (unidades +227, tabla ~−240). De paso, un bug chico: tras un desmayo el hipocampo
reanotaba el momento viejo y esa noche la propia no repasaba.

Dos llaves, apagadas (misma vida con ellas en 0):
- `ANCLA_V` (achica de a poco el valor de las unidades activas del estado). 0,001: malestar 0,268 → 0,250 (z −2,1),
  trabadas 10,9 → 5,5 % (z −2,4), heridas +6 % (z +1,9). Confirmación con otras 128 semillas (`--desde 90000`):
  malestar −0,009 (z −1,0), trabadas 7,0 → 4,7 % (z −1,0), solo el año 2 mejora claro (z −3,5). Y en las dos
  corridas alguna vida tiene el V de las unidades desbocado (`dg V` medio 2·10¹¹; con 0,005 llega a −1·10³⁸): anclar
  solo las unidades deja que la tabla compense sin freno. **Apagada**: la mejora no se confirma y abre una deriva.
- `OLVIDAR_ULTIMO` (no reanotar el momento viejo tras un desmayo): malestar −0,006 (z −0,6), trabadas neutras.
  **Apagada** (el arreglo es correcto pero no se nota).

Runs de Actions: 45935434601, 45935445776, 45935456456, 45943106019. Sigue: atacar el reparto en la raíz (que la
tabla y las unidades no puedan derivar en direcciones opuestas, por ejemplo una sola V con la tabla como sesgo, o
acotar el valor de las unidades), mirando siempre que `dg V` quede finito.

`TOPE_V_PROPIO` (tope a |v| de las unidades, 5 y 20): trabadas 10,9 → 10,9 %, casi la misma vida. Mirando vida por
vida, solo 5 de las 14 trabadas tienen V desbocado; las otras 9 tienen V ≈ −0,5. **La deriva de V es síntoma de
unas pocas, no la causa. Apagada.**

**Causa real (workflow de 3 lentes con vidas sueltas instrumentadas):** la vida trabada no elige quedarse: está en un
bolsillo de 1–3 celdas (cueva o borde) cuya única salida es una espina (PELIGRO), y choca contra la roca miles de veces
(60105: 30.321 choques, 0 pasos libres); la comida está a la vista en el 61–91 % de los ticks con hambre. Con
`PELIGRO_SIN_MALESTAR` el paso hacia PELIGRO no recibe la temperatura del malestar, y PREDICE_ACTOR le da ≈ −9 (la
integridad baja con el hambre y eso agranda lo que predice perder). Como nunca la cruza, nunca aprende que pincharse
es menos grave que morirse de hambre; el desmayo la despierta en el mismo lugar.

`PELIGRO_DESESPERA` (fracción de la temperatura por malestar que vuelve al paso hacia PELIGRO). Semillas 60000:
0,25 trabadas 5,5 %, heridas 451 → 348; **0,5 trabadas 4,7 % (z −1,9), heridas → 304 (z −8,7), malestar −0,015**;
1 malestar peor (año 2 z +4,7). Confirmación de 0,5 con semillas 90000: **heridas 467 → 299 (z −10,8)** pero
trabadas 7,0 → 7,0 %, malestar +0,010 (z 0,9) y año 2 peor (z +3,7). **Apagada**: baja mucho las heridas pero no
destraba ni mejora el malestar. Runs: 45948405250, 45948414390, 45960104771, 45960116662, 45960127931, 45970523103.

Sigue: `DUDA_PROPIA` (lo que no se prueba se pone en duda: el peso y la predicción de una unidad de movimiento pierden
confianza con el tiempo sin probarla). En vidas sueltas liberó las 6 trabadas probadas (hambre ~90 → 15–23 %, sanas
igual) con heridas +30–50 %; falta guardarla en el formato de guardado y medirla en pares.

`DUDA_PROPIA` (peso y predicción de cada unidad de movimiento × D/(D + pasos sin probarla), y el miedo innato a
PELIGRO se afloja igual), semillas 60000: D=200 heridas 451 → 814 (z +14), malestar peor; D=500 trabadas 4,7 %
(z −1,9), heridas → 743 (z +13), año 2 peor; D=2000 trabadas 5,5 % (z −1,6), malestar −0,010 (z −0,8), heridas → 596
(z +7). Duda también de los peligros bien aprendidos. Con `PELIGRO_DESESPERA=0,5` (tras arreglar que DUDA pisaba su
temperatura; se toma la mayor): malestar +0,017, trabadas 10,2 %, año 2 peor (z +4,1). **Apagadas.** Runs: 45995071744,
45995087539, 45995103665, 46015646526. Ninguna de las cinco llaves de esta vuelta destraba de forma que se confirme:
las trabadas (7–11 %) siguen; lo que sí se sostiene es que `PELIGRO_DESESPERA` baja heridas un tercio.

### Trabadas: ¿la espina de la puerta se corre? y `VALE_LA_PENA` (2026-11-27)

Diagnóstico nuevo en comparar (`dg bols ...`, solo mira, misma vida): un **bolsillo** es donde, sin pisar espinas, llega
a 3 celdas o menos, pero pisándolas sale. Cuenta entradas, **aperturas** (la espina se corre sola y queda salida
libre), salidas por esa apertura, cruces pisando la espina, racha, desmayos y comida a la vista. 64 vidas × 5 M,
semillas 60000 (run 46028117693), separando por vida:

| | sanas (55) | trabadas (9) |
|---|---|---|
| % hambre | 10,8 | 94,8 |
| % del tiempo en bolsillo | 0,0 | 32,3 |
| entradas a bolsillo | 18,2 | 1,1 |
| aperturas (la espina se corre) | 1,3 | **0,0** |
| salidas por apertura | 1,3 | 0,0 |
| cruces pisando la espina | 14,4 | 0,8 |
| racha máxima en bolsillo (ticks) | 388 | 1,6 M |
| desmayos en bolsillo | 0 | 987 |

Lecturas: 1) las sanas entran a bolsillos seguido y salen enseguida, **casi siempre pisando la espina** (14 de 18);
cuando la espina se corre, salen siempre. 2) en las trabadas la espina de la puerta **nunca se corre** (solo se mueve
a celdas vacías y una al azar de todas por vez): la pregunta "si se corre, ¿por qué no sale?" no aplica, nunca tuvo la
salida libre. 3) **las trabadas pasan solo ~1/3 del tiempo en el bolsillo**: el otro ~60 % están con hambre afuera. El
bolsillo es una parte, no toda la traba.

`VALE_LA_PENA` (propia; al paso hacia PELIGRO se le suma lo que sus unidades ya aprendidas dirían del paso siguiente
en la misma dirección, mirando desde la espina; si suma, ese paso recupera la temperatura del malestar), 1, 128 pares
× 5 M, semillas 60000 (run 46028985424): en las trabadas el tiempo en bolsillo **41 → 8 %**, la racha 2,1 M → 0,26 M,
desmayos en bolsillo 1.274 → 245: **sí las saca del bolsillo**. Pero trabadas 10,9 → 9,4 % (z −0,4), malestar +0,006
(z 0,4), hambre de las sanas 10,7 → 13,3 %, novedades −126 (z −6,4), quieta +5 puntos (z 2,9), peor 10k hambre
z +2,8. Salen del bolsillo y quedan con hambre afuera. **Apagada.**

Sigue: entender el ~60 % de la traba que no es bolsillo (dónde está y qué hace la vida trabada con hambre afuera).

### Trabadas fuera del bolsillo: congelada en campo abierto (2026-11-27)

Diagnóstico nuevo (`dg hh ...`: con hambre fuera del bolsillo; `dg hq p ...`: qué prefiere cuando está despierta y
quieta), 64 vidas × 5 M, semillas 60000 (runs 46042033440, 46044771264). De las 9 trabadas: 3 en bolsillo, 1 en un
corral de 4–15 celdas, 1 chocando (p choca 0,84) y **4 en campo abierto (60013, 60014, 60025, 60042) sin moverse en
millones de ticks**: caja recorrida por cada 1.000 ticks de 1,1 celdas (sanas 27), 81 % despierta y quieta, y
**p(quedarse) = 1,00** (sanas: libre 0,42, choca 0,38, quedarse 0,18).

Causa (una vida, 60013, con prints temporales): no es máscara, ni NaN, ni temperatura baja (4–6), ni el cuerpo, ni
una medición vieja. **El crítico de la propia se desboca** cerca de la decisión 25.200: el error TD pasa de ±3 a −433,
+2.411, −41.607. La tabla V y las unidades persiguen el mismo delta y juntas corrigen de más. Esos golpes entran al
actor de las unidades de movimiento (sin freno) y dejan h(moverse) ≈ −460 a −1.060 contra h(quedarse) ≈ −170: con
p = 1 el gradiente de lo elegido es 0 y lo demás no se sortea nunca más. Punto fijo sin salida. Falta confirmar en
las otras tres.

`TOPE_DELTA_PROPIO` (tope al error TD cuando la mente es la propia; 17 ≈ MALESTAR_MAXIMO/(1−γ)). Diagnóstico nuevo:
`dg td max`, `dg td >100 tick`, `dg % p>=0.999`. Semillas 60000, 128 pares × 5 M (run 46057470365): sin tope, 8 de
128 vidas tienen |delta| > 100 (hasta 1,6 M), **todas las congeladas** (60013, 60014, 60025, 60042, más 60075 y
60120); en las sanas nunca pasa de ~25. Con tope: 60013 hambre 94 → 8 %, 60014 95 → 6, 60120 95 → 13, 60075 72 → 7,
60025 95 → 33, 60042 95 → 80 (se descongela pero cae en un bolsillo); congelada (p ≥ 0,999) 81 % → 0–3 %.

| | semillas 60000 | semillas 90000 (run 46061266930) |
|---|---|---|
| malestar | 0,268 → 0,253 (z −2,2) | 0,253 → 0,243 (z −1,8) |
| % hambre | 19,7 → 16,3 (z −2,2) | 15,7 → 13,5 (z −1,7) |
| % trabadas | 10,9 → 7,8 (z −1,6) | 7,0 → 3,9 (z −2,0) |
| desmayos | 531 → 393 (z −2,3) | 392 → 310 (z −1,7) |
| heridas | 451 → 471 (z 1,6) | 467 → 488 (z 1,5) |
| vidas con \|delta\| > 100 | 8 → 0 | 5 → 0 |

Las dos corridas van para el mismo lado (256 pares juntos: malestar z ≈ −2,8, trabadas z ≈ −2,6); heridas +4 %.
**Prendido** (`TOPE_DELTA_PROPIO = 17`). La referencia no cambia (en las vidas cortas de prueba el delta nunca pasa
de 17). Las trabadas que quedan son casi todas de bolsillo (la espina por puerta).

### Trabadas de bolsillo: por qué no vuelve a cruzar, y `TOPE_ACTOR` (2026-11-27)

Vidas sueltas instrumentadas (60035, 60116 y sanas): **entra al bolsillo pisando la espina desde afuera** (la
espina no se mueve atrás suyo, no hay desmayo). Adentro, el paso a la espina es el único evaluado sin la temperatura
del malestar (0,3 contra 4–5,4, por `PELIGRO_SIN_MALESTAR`) y `PREDICE_ACTOR` le pone −3 a −9: entra pinchada, la
integridad no vuelve mientras pasa hambre, y con `gusto = peso × (equilibrio − cuerpo)` la pérdida de integridad
predicha pesa más cuanto menos le queda. p(espina) ≈ 1e−7 a 1e−13, y empeora con el tiempo. Las sanas que cruzan
llegan enteras (el −9 casi no está) y ya aprendieron un término positivo para esa dirección (+3 a +6,5).

`TOPE_ACTOR` (tope ±T a lo que `PREDICE_ACTOR` suma o resta a cada movimiento), T=2, 128 pares × 5 M:

| | semillas 60000 (run 46072513643) | semillas 90000 (run 46072517084) |
|---|---|---|
| malestar | 0,253 → 0,257 (z 0,5) | 0,243 → 0,246 (z 0,3) |
| % trabadas | 7,8 → 7,8 | 3,9 → 5,5 (z 0,6) |
| % en bolsillo | 5,7 → 3,0 (z −2,0) | 2,7 → 1,7 |
| cruces de espina | 14,7 → 24,1 (z 5,0) | 14,0 → 18,6 (z 2,5) |
| heridas | 471 → 590 (z 5,3) | 488 → 598 (z 2,5) |

Vida por vida: **libera muchas de bolsillo** (60035 hambre 95 → 13 %, 60105 93 → 11, 60116 96 → 17, 60117 79 → 7,
90064 87 → 25), **pero traba otras nuevas en campo abierto** (60013 8 → 95, 60070 3 → 88, 90046 10 → 95, 90061
5 → 95; quietas 50–70 %, sin congelarse). El tope achica también el alivio predicho que la lleva a comer. Neto: nada,
y +24 % de heridas. **Apagada.** Lección: el tope tiene que tocar solo el costo predicho (el lado negativo), no el
alivio.

`TOPE_COSTO` (tope solo al costo: lo que `PREDICE_ACTOR` resta no pasa de −T; el alivio entra entero), T=2,
128 pares × 5 M:

| | semillas 60000 (run 46082966813) | semillas 90000 (run 46082969953) |
|---|---|---|
| malestar | 0,253 → 0,253 (z 0) | 0,243 → 0,249 (z 0,6) |
| % trabadas | 7,8 → 7,0 (z −0,4) | 3,9 → 4,7 (z 0,3) |
| cruces de espina | 14,7 → 18,3 (z 2,0) | 14,0 → 17,5 (z 2,1) |
| racha más larga en bolsillo | 285 k → 166 k (z −2,1) | 121 k → 47 k (z −1,1) |
| heridas | 471 → 573 (z 4,0) | 488 → 676 (z 1,4) |

Vida por vida (corrige una primera lectura del promedio): **libera 8 trabadas** (60017 95 → 12 %, 60035 95 → 9,
60116 96 → 40, 60117 79 → 7, 90036 96 → 17, 90064 87 → 26, 90069 92 → 11, 90082 91 → 39) **pero traba 8 sanas**
(60010, 60054, 60063, 90000, 90005, 90013, 90115, 90123: de 5–20 % a 62–95 %). Las nuevas quedan en campo abierto,
quietas 50–77 % con hambre y eligiendo **chocar** contra algo (p 0,6–0,95), con 2.000–4.500 desmayos. Lectura: con
hambre casi todos los movimientos predicen costo; con el tope todos quedan iguales en −2 y se borra la diferencia
entre "malo" y "menos malo" que la guiaba (lo mismo que pasó con `TOPE_ACTOR`). Neto cero en trabadas y malestar,
+22 a +38 % de heridas. **Apagada.** Lección: un tope fijo al costo aplana justo cuando tiene hambre; si se toca el
costo, tiene que ser sin borrar las diferencias entre movimientos.

Además, revisando las 15 trabadas de la base: 11 viven 77–99,6 % del tiempo en un bolsillo de ≤3 celdas (racha
3–5 M ticks), 2 (60057, 90074) en un encierro de 4–15 celdas con espina en la puerta que `dg bols` no ve (solo mira
≤3 celdas), y solo 2 (60017, 90036) tienen hambre en campo abierto de verdad. "Sale del bolsillo y sigue con hambre
afuera" era falso. Lo refutado: que la red se desinfle (|w| bajo y V≈0 llegan **después** de trabarse; se traba de
golpe en ~10 k ticks con la red sana) y que el bucle de desmayos deje sin dopamina (|δ| no se apaga).

### `TEMP_COSTO`: el costo predicho de la espina con la temperatura del malestar (2026-11-27)

`TEMP_COSTO=True`: hacia un PELIGRO visible, el costo que `PREDICE_ACTOR` predice se divide por la temperatura
del malestar y el miedo del actor sigue con la base (no aplana diferencias como `TOPE_COSTO`). Nueva métrica
`dg % encierro espina` (encierros de hasta 15 celdas con espina por salida). 128 pares × 5 M:

| | semillas 60000 (run 46091636445) | semillas 90000 (run 46091639013) |
|---|---|---|
| malestar | 0,253 → 0,263 (z 1,1) | 0,243 → 0,241 (z −0,4) |
| % trabadas | 7,8 → 9,4 (z 0,6) | 3,9 → 3,1 (z −0,4) |
| % encierro espina | 6,5 → 3,9 (z −2,2) | 3,2 → 0,8 (z −2,2) |
| cruces de espina | 14,7 → 27,1 (z 4,7) | 14,0 → 26,3 (z 3,8) |
| heridas | 471 → 635 (z 7,9) | 488 → 724 (z 3,0) |

Vida por vida: libera 9 trabadas, pero traba 10 sanas en campo abierto, casi todas en el mismo patrón que con
`TOPE_COSTO`: quietas con hambre y eligiendo chocar (p 0,66–0,90). Neto cero y +35–48 % de heridas. **Apagada.**
Lección (tres llaves seguidas, `TOPE_ACTOR`, `TOPE_COSTO`, `TEMP_COSTO`): sacarlas del encierro se logra, pero
cualquier cambio que la haga cruzar más espinas reparte de nuevo qué vidas caen en la **traba de chocar** en campo
abierto (que ya existe en la base: 60017). El encierro y la traba de chocar compiten por las mismas vidas; la que
hay que entender ahora es la de chocar.

### La traba de chocar (2026-11-27, diagnóstico sin llave)

Investigación con 9 hipótesis, cada una con verificación adversarial, y vidas sueltas instrumentadas (60017 A,
60063 A/B, 60002 B y 60010 B). "Chocar" es elegir un movimiento hacia una celda no transitable (roca, borde o pila)
y quedarse en el lugar.

- **Lo que la arma son los pesos `w` de las unidades de movimiento de la propia.** No es `PREDICE_ACTOR`, ni el
  crítico, ni el desmayo. En 60017 A la ventaja de chocar sobre moverse a una celda libre es 10,97: `w` pone +10,88 y
  `PREDICE_ACTOR` +0,10.
- **Para el cuerpo, chocar y quedarse son lo mismo** (no se mueve, no gasta). Aun así el actor aprende chocar +2,92 y
  quedarse −2,16: le acredita al movimiento intentado lo que en realidad fue quedarse.
- **El 93–99,7 % de esas muestras cae en el borde del mapa.**
- **Lo refutado:**
  - El crítico apagado: `dg V` es solo la parte de las unidades, y la V total ≈ r/(1−γ) es correcta.
  - El |δ| chico: llega después de trabarse.
  - Que haya dos subtipos (pinchadas y silenciosas): es un continuo, y la mitad no entra en ninguno.
  - Un evento previo común: no hay ninguno. El hambre, los desmayos y el recorrido corto son consecuencias.
- **Bug aparte:** con `TOPE_COSTO` la predicción `q` de energía se desborda (−1e12 a −1e300 en 60054, 60063, 90115 y
  90123), porque el tope no frena lo que se aprende. En la base, `dg q energía` da NaN en 90036 (la congelada) y en
  90126.

Sigue: la llave `CHOQUE_ES_QUEDARSE`. Cuando elige moverse y no cambia de celda, el crédito va a quedarse, que es lo
que pasó. Se mide en pares, y `hq p queda` no tiene que reemplazar a `choca`.

### `CHOQUE_ES_QUEDARSE` (2026-11-28)

Si eligió moverse y no se movió, la propia aprende "quedarse" en lugar del movimiento intentado. 128 pares × 5 M:

| | semillas 60000 (run 46100568460) | semillas 90000 (run 46100570979) |
|---|---|---|
| malestar | 0,253 → 0,509 (z 30) | 0,243 → 0,506 (z 36) |
| % trabadas | 7,8 → 85,9 | 3,9 → 87,5 |
| p chocar (quieta con hambre) | 0,37 → 0,94 | 0,36 → 0,96 |
| desmayos | 393 → 2.182 | 310 → 2.146 |

Desastre: casi todas las vidas caen en la traba de chocar. Por qué: el actor aprende con
`w_b += α·δ·(1[b=a] − p_b)`. Si chocar nunca es "la elegida", su peso solo recibe `−α·δ·p_b`, y con δ negativo
(le fue mal) eso lo **sube**. Chocar se refuerza cada vez que le va mal y nunca se castiga. **Apagada.** Confirma
que la traba vive en el crédito del actor a los movimientos bloqueados: tocar ese crédito la mueve de 8 a 87 %.
Lección: cualquier arreglo tiene que seguir acreditando la acción elegida.

### `CHOQUE_COMPARTE` (2026-11-28)

Si chocó, la propia acredita la elegida como siempre y además quedarse (dos términos de gradiente). 128 pares × 5 M:

| | semillas 60000 (run 46106265797) | semillas 90000 (run 46106268585) |
|---|---|---|
| malestar | 0,253 → 0,558 | 0,243 → 0,555 |
| % trabadas | 7,8 → 99,2 | 3,9 → 100 |
| p chocar (quieta con hambre) | 0,37 → 0,96 | 0,36 → 0,97 |

Peor que `CHOQUE_ES_QUEDARSE`. Por qué: sumando los dos términos, chocar recibe `α·δ·(1 − 2·p_chocar)`.
Cuando p_chocar pasa de 0,5, con δ negativo (le fue mal) el peso **sube** igual: es el mismo pozo, corrido a 0,5.
(La prueba de humo de 2 vidas × 200 k daba bien: con pocas vidas cortas no se ve.) **Apagada.** La forma
estable de "aprender lo que pasó" sería el gradiente del evento "no se movió", `∇log(p_chocar + p_quedarse)`:
a cada una le toca `p_b/(p_chocar+p_quedarse) − p_b`, que nunca cambia de signo.

### `CHOQUE_EVENTO` (2026-11-28)

Si chocó, la propia aprende el evento "no se movió": el gradiente de `log(p_elegida + p_quedarse)`, que a cada una
le da `p/(suma) − p` y no cambia de signo. 128 pares × 5 M:

| | semillas 60000 (run 46114696250) | semillas 90000 (run 46114698557) |
|---|---|---|
| malestar | 0,253 → 0,253 (z −0,1) | 0,243 → 0,244 (z 0,1) |
| % trabadas | 7,8 → 6,3 (z −1,0) | 3,9 → 5,5 (z 1,0) |
| p chocar / p quedarse | 0,37 → 0,42 / 0,20 → 0,16 | 0,36 → 0,44 / 0,20 → 0,15 |
| heridas | 471 → 503 (z 2,4) | 488 → 493 (z 0,3) |

Estable, sin pozo, pero neutra. Vida por vida libera 4 (60017 95 → 45, 60047 95 → 9, 60078 92 → 54, 90036 96 → 59)
y traba 4 (60045, 90000, 90004, 90086): es ruido. Chocar y quedarse pasan a aprender lo mismo, pero eso no saca a
las trabadas: la ventaja de chocar no venía solo del crédito del choque. **Apagada.**

### `PRED_POR_HUELLA` (2026-11-28)

Bug: la q de energía daba NaN en dos vidas base. En 90126 era solo la métrica (`mm` de una lista vacía da NaN cuando en el último tick no hay unidades de movimiento activas); la mente estaba sana (|q| ≤ 0,6, 23.177 comidas). En 90036 era real: `Propia::predecir` divide el error de predicción por `n` = activas de este tick, pero lo aplica a toda la huella con `ev` (γλ = 0,76). Yendo y viniendo entre un estado denso (n ≈ 477) y uno ralo, el paso efectivo vale 0,5·Σev/n > 1 (medido 1,25, 2,05 y 3,23): el error alterna de signo y crece ×1,2 por tick hasta inf y NaN, entra a `h` por `PREDICE_ACTOR` y clava al actor (entropía 0,005, 38 comidas). Lo de TOPE_COSTO (q a −1e12…−1e300) es el mismo crecimiento sin llegar a inf.

Llave: dividir por `max(n, Σev de la huella)`. Dos tandas de 128 pares, 5 M ticks (runs 46147203551, 46147205758):

| | A base | B llave | z |
|---|---|---|---|
| malestar (60000) | 0,253 | 0,258 | 0,8 |
| % trabadas (60000) | 7,8 | 8,6 | 0,6 |
| malestar (90000) | 0,243 | 0,242 | −0,3 |
| % trabadas (90000) | 3,9 | 3,9 | 0,0 |

Vida por vida: libera 60017 y 90036 (38 → 19.931 comidas), traba 60018, 60045 y 90000. Ningún NaN de la mente con la llave. Neutra en conjunto: **apagada** por la regla, aunque es un arreglo numérico real. Falta: la métrica con lista vacía y la misma división en el crítico propio (`ac = …/n·δ` aplicado con `ev`).

### Métrica `dg q energía` y `CRITICO_POR_HUELLA` (2026-11-28)

La métrica ya no da NaN cuando en el último tick no hay unidades de movimiento activas: promedia todas las de movimiento vivas (no cambia la vida). `CRITICO_POR_HUELLA`: el crítico propio divide su paso (`ac`) por `max(n, Σev de la huella)`, igual que `PRED_POR_HUELLA`. 128 pares × 2 tandas, 5 M ticks:

| B | malestar 60000 | trabadas 60000 | malestar 90000 | trabadas 90000 | libera / traba |
|---|---|---|---|---|---|
| CRITICO_POR_HUELLA (runs 46160844971, 46160851689) | 0,253 → 0,261 (z 1,2) | 7,8 → 9,4 % | 0,243 → 0,245 | 3,9 → 4,7 % | 4 / 7 |
| las dos llaves (runs 46160858064, 46160864745) | 0,253 → 0,252 | 7,8 → 6,3 % | 0,243 → 0,242 | 3,9 → 4,7 % | 6 / 5 |

Las dos neutras: **apagadas**. Las dos liberan a 90036 (el crítico solo también: con el paso acotado el TD no la clava); el resto de las trabadas no viene de esta división. `TOPE_DELTA_PROPIO` sigue haciendo falta.


**Prendidas las dos** (2026-11-28, decisión del usuario): neutras en conjunto, pero arreglan la explosión numérica de 90036. La referencia no cambia (sus configs no las usan).

### `ESTADO_SIN_RUMBO`: de dónde sale la ventaja de chocar (2026-11-28)

Investigación (tres hipótesis en paralelo, con instrumentación en vidas trabadas):

- **Freno por uso / ritmo raro: falso.** Con `RASGOS='propios'` el `DECAE_ACTOR` frena el vector `w` de la mano, que esta mente no usa: con 0, 1e-4 o 0,01 la vida da igual bit a bit. `DECAE_PROPIO` vale 0 y `RITMO_RARO` 1.
- **Predicción del cuerpo (`PREDICE_ACTOR`): falso.** Su parte de h[chocar] − h[quedarse] es ~0,005, unas 300 veces menos que los pesos w.
- **Aliasing de las unidades de movimiento del borde: falso**, pesan −0,3 a +0,4. La ventaja (+1,9 en el borde de 90000) viene de las **unidades del estado**, que tienen un peso propio por dirección absoluta. Como varias están prendidas casi siempre, son una brújula fija que no sabe dónde está ni si hay paso. Un rumbo fijo en mapa cerrado termina en el borde; ahí chocar no cambia el estado, V se ajusta, δ ≈ 0 (medido −0,0013) y nadie corrige el sesgo. Quedarse es otra acción y se castiga con el hambre: por eso chocar le gana.

Llave: en las unidades del estado, el gradiente de los cuatro movimientos se reemplaza por su promedio (pueden decir moverse o no, no hacia dónde; el rumbo queda a las unidades de movimiento, que ven cada dirección). No es receta: no dice qué es chocar. 128 pares × 2 tandas, 5 M ticks (runs 46188479296, 46188499417):

| | 60000 A | 60000 B | z | 90000 A | 90000 B | z |
|---|---|---|---|---|---|---|
| malestar | 0,252 | 0,232 | −2,6 | 0,242 | 0,227 | −2,3 |
| % trabadas | 6,3 | 1,6 | −2,5 | 4,7 | 0,8 | −2,3 |
| % hambre | 15,7 | 9,1 | −3,8 | 13,2 | 7,5 | −3,8 |
| heridas | 476 | 284 | −16,0 | 484 | 279 | −14,6 |
| mordidas | 232 | 202 | −2,6 | 228 | 203 | −2,6 |
| comidas | 22.237 | 22.891 | 1,3 | 22.721 | 23.600 | 2,1 |

Vida por vida: libera 11 (60042, 60046, 60047, 60048, 60071, 60078, 90000, 90034, 90064, 90074, 90096), **no traba ninguna**. Siguen trabadas 60035, 60057 y 90082. Mejora en todo: **prendida** por defecto. Las heridas bajan 40 %: la brújula también lo empujaba contra los peligros.

### Las 3 trabadas que quedan y `GUSTO_TOPE` (2026-11-28)

Con `ESTADO_SIN_RUMBO` prendida quedan 3 trabadas en 256 vidas, todas encerradas con una espina como única salida: 60035 (bolsillo de 1 celda), 60057 (encierro de 6 en el borde, dos espinas) y 90082 (bolsillo de 3 en el borde). Ven comida afuera 61–74 % del tiempo. Mecanismo común: el costo predicho de pisar la espina (`PREDICE_ACTOR`, −4 a −13) a temperatura 0,3 (`PELIGRO_SIN_MALESTAR`) deja p ≈ 1e−4 a 1e−11; quedarse y chocar no predicen costo porque la predicción mira un solo paso y el hambre que se junta tick a tick no entra; y el gusto de la integridad, 2·(1−I), crece con el hambre y los desmayos: cuanto más necesita salir, más miedo. Nunca vuelve a pisar la espina, así que su q no se corrige, y δ ≈ 0.

`GUSTO_TOPE=0,3` (tope ±G a la distancia al equilibrio en el gusto). 128 pares × 2 tandas, 5 M ticks (runs 46199798171, 46199804269):

| | 60000 A | 60000 B | z | 90000 A | 90000 B | z |
|---|---|---|---|---|---|---|
| malestar | 0,232 | 0,233 | 0,1 | 0,227 | 0,230 | 1,0 |
| % trabadas | 1,6 | 0,8 | −1,0 | 0,8 | 0,0 | −1,0 |
| % hambre | 9,1 | 8,9 | −0,2 | 7,5 | 8,3 | 1,1 |
| heridas | 284 | 290 | 0,9 | 279 | 277 | −0,4 |

Libera 60035 y 90082, no traba ninguna; 60057 sigue. En conjunto neutra: **apagada**. Lo que falta atacar es la miopía: que quedarse vea el costo que se acumula en una ventana.

### `COSTO_VENTANA` (2026-11-28)

Contra la miopía de las 3 trabadas: mientras repite la misma acción sin cambiar de lugar (quedarse o chocar), las unidades de movimiento de esa acción aprenden el cambio del cuerpo acumulado en la racha (memoria ~W pasos), no solo el del paso. Se guarda y retoma. W=20, 128 pares × 2 tandas, 5 M ticks (runs 46212184778, 46212190631): malestar 0,232 → 0,232 (z −0,3) / 0,227 → 0,229 (z 1,0), trabadas 1,6 → 1,6 / 0,8 → 0,8 %, heridas y hambre iguales. No libera ni traba ninguna: 60035, 60057 y 90082 siguen. **Apagada.** No se diagnosticó por qué no alcanza; una sospecha es que la q de movimiento se aprende como ventaja sobre lo que ya predicen las unidades del estado, que también ven el goteo.

**Por qué no alcanza (diagnóstico, 2026-11-29).** (1) La ventana nunca se llena: en el bolsillo alterna quedarse y los 3 choques (p ≈ 0,2–0,29 cada uno), rachas de 1,35 pasos en promedio (máx. 11) en 60035 y 1,5 en 90082; lo acumulado queda ~30 % sobre el goteo de un tick. (2) Las unidades del estado ya predicen ~10× el goteo; a las de movimiento les queda una ventaja de −0,001 a −0,002. (3) La causa principal es la temperatura: un costo que comparten todas las acciones libres se cancela en la softmax, y la espina se elige a 0,3 (logit −25 a −37, p ≈ 6e-12) contra ~5 el resto; nunca la vuelve a pisar, así que su miedo no se corrige. Descartados: recorte de cum, `GAMMA_PRED`, confianza. Además, un control (60035 sin llave) no salió del bolsillo y `% trabadas` marcó 0: leerla junto a `dg % encierro espina`.

### `TEMP_COSTO` re-medida sobre `ESTADO_SIN_RUMBO` (2026-11-29)

Como el cuello es la temperatura, volví a medir `TEMP_COSTO` (apagada el 2026-11-27 porque trababa sanas en la traba de chocar, que armaba la brújula fija ya sacada). 128 pares × 2 tandas, 5 M ticks (runs 46223713613, 46223719927):

| métrica | tanda 60000 | tanda 90000 |
|---|---|---|
| malestar | 0,232 → 0,230 (z −0,6) | 0,227 → 0,225 (z −0,9) |
| heridas | 284 → 358 (z +10,4) | 279 → 356 (z +11,4) |
| % hambre | 9,1 → 8,3 | 7,5 → 6,9 |
| % trabadas | 1,6 → 0,8 | 0,8 → 0,0 |
| dg % encierro espina | 1,76 → 0,94 | 0,87 → 0,26 |

Vida por vida: libera las 3 (60035, 60057, 90082), traba 1 (60046). La traba de chocar ya no aparece, pero las heridas suben 26 % y el malestar no mejora: **apagada** por la regla. Ablandar el miedo a la espina saca del bolsillo, pero lo paga pisando espinas en todas las vidas.

### `TEMP_COSTO_HAMBRE` (2026-11-29)

`TEMP_COSTO` solo con la energía bajo un umbral: el miedo a la espina se entibia cuando el hambre aprieta, y las sanas (casi nunca con hambre) lo conservan. Umbral 0,2, 128 pares × 2 tandas, 5 M ticks (runs 46231222730, 46231224528):

| métrica | tanda 60000 | tanda 90000 |
|---|---|---|
| malestar | 0,232 → 0,229 (z −1,0) | 0,227 → 0,227 (z 0,0) |
| heridas | 284 → 311 (+9 %, z +4,4) | 279 → 297 (+6 %, z +3,5) |
| % hambre | 9,1 → 8,2 | 7,5 → 7,6 |
| % trabadas | 1,6 → 0,0 | 0,8 → 0,0 |
| dg % encierro espina | 1,76 → 0,59 | 0,87 → 0,38 |

Libera las 3 (60035, 60057, 90082) y no traba ninguna: 0 % de trabadas en las dos tandas. Las heridas bajan de +26 % a +6–9 %. Pero el malestar en conjunto no mejora (3 vidas de 128 no mueven el promedio): **apagada** por la regla, igual que `GUSTO_TOPE`; **prendida** igual (2026-11-29) a pedido, con `TEMP_COSTO=True`: deja 0 trabadas y no empeora el malestar. Es la mejor candidata para cuando se decida si liberar las últimas trabadas vale unas heridas de más.


### Mordidas: MOVIL_PROPIA, y el refugio que no era (2026-11-29)

**Mordidas.** La propia ve al predador con el mismo código que una espina (PELIGRO): lo que aprende de "me alejo de PELIGRO" lo aprende casi siempre de espinas quietas, donde alejarse no importa. Por eso no aprende a huir: 68 mordidas por mil ticks con el predador a ≤ 2, contra 15–31 de la mano. MOVIL_PROPIA le da átomos de movimiento: "me acerco a algo que se movió a distancia d" (6) y "me alejo" (1). Algo se movió si una celda a la vista tiene ahora algo que en el paso anterior estaba en una vecina y ya no está ahí. No dice qué es ni si es malo. Usa los casilleros 7–14 de los átomos de movimiento, libres con la distancia fina: apagada, la vida es la misma bit a bit. Lo olido y lo sentido de lejos no cuenta, porque es un "hacia allá" que salta al caminar. Se guarda y retoma (isto, isto_t). 256 pares × 200 k: malestar 0,293 → 0,293 (z 0,1), mordidas/1k pred<=2 67,9 → 66,8 (z −0,4), % huye −1,6 (z −1,5), heridas iguales. **Neutra: apagada.** Las mordidas son raras (~11 por vida de 200 k): puede hacer falta medirla en vidas de 5 M.

**Refugio.** El "duerme en refugio propio 35 %" de la etapa 14 era sobre todo un espejismo. 
efugio() cuenta cualquier hueco entre dos cierres, y el borde del mapa y la roca cierran. La brújula fija la llevaba al borde, y ahí dormía en "refugio" sin haber armado nada (CHOQUE_ES_QUEDARSE, 87 % trabadas: 6 → 25 %; ESTADO_SIN_RUMBO: 5,5 → 0,9 %). Bajo techo duerme 0,01 % de las noches, y arma unas 2 vigas por vida de 5 M. Métrica nueva % duerme refugio armado: refugio fuera de la cueva con una pila de 2+ en la celda o al lado, o un fuego cerca. Solo mira, fuera de la referencia. El refugio armado de verdad sigue sin aparecer. Además dormir no lo elige: el sueño la agarra donde esté, así que aunque armara un techo tendría que aprender a estar ahí cuando se cansa.
**En vidas largas (2026-11-29):** 128 pares × 2 tandas, 5 M ticks (runs 46267874333, 46267899591). Mordidas/1k pred<=2 73,4 → 74,1 (z 0,6) / 68,8 → 68,2 (z −0,3); malestar 0,229 → 0,225 (z −1,8) / 0,227 → 0,227; heridas +3 / +2 % (z 2,0 / 1,0); % huye igual. Tampoco con años aprende a huir: **sigue apagada**. Ver que algo se mueve no alcanza; falta saber que lo que se mueve fue lo que mordió (la mordida llega cuando el predador ya está encima y el crédito va a lo que había en ese momento). Refugio armado: 0,05–0,18 % de las noches.

### PREDADOR_DESPUES y ACOSTARSE (2026-11-29)

**PREDADOR_DESPUES** (el predador se mueve después del paso de Angri, para que la mordida se aprenda en el paso que la causó). 256 pares × 200 k: mordidas 11,3 → 22,6 (z 17,4), malestar +0,004 (z 2,1), desmayos +2,3; las mordidas por tick cerca no cambian (67,9 → 66,6). El mundo se vuelve más difícil (puede morder justo después de que se acerca): **apagada**. Además la sospecha era falsa: con λγ = 0,76 la huella ya le pasa el 76 % del dolor al paso que la dejó al lado del predador.

**ACOSTARSE=m** (con sueño, a m o menos del umbral, quedarse quieta la duerme ahí; si no, el sueño la vence a m por encima): elegir dónde dormir sin acción nueva. 256 pares × 200 k, m = 0,1 / 0,25: malestar +0,005 (z 2,5) / +0,008 (z 3,9), sueños 373 → 404 / 918 (sueño cortado), comidas −10 / −23, refugio armado 0,09 → 0,11 / 0,12 %, mordidas −0,5 / −0,4 (z −1,6 / −1,2). Se acuesta donde la agarre quieta, no donde conviene: **apagada**. Para que elegir el lugar sirva tendría que llegarle lo que pasa mientras duerme (frío, mordidas), y el sueño corta la huella (olvidar_paso).
### SUENO_CUENTA: lo vivido durmiendo le llega al lugar donde se durmió (2026-11-29)

El sueño corta la huella (olvidar_paso): ni el frío ni las mordidas de la noche le llegan al paso con que se durmió, así que el lugar donde duerme no se aprende. Llave: al dormirse guarda el último paso despierto (el momento y sus sentires); mientras duerme suma −RECOMPENSA_ESTADO·malestar por tick y cuenta las mordidas; al despertar (por adenosina o por una mordida) repasa ese paso una vez, con recompensa SUENO_CUENTA × (promedio de la noche) − DOLOR × mordidas. Se guarda y retoma (campo opcional sueno de la propia; 
etomar IDÉNTICO). 256 pares × 200 k:

| | SUENO_CUENTA = 10 | SUENO_CUENTA = 50 |
|---|---|---|
| malestar | 0,293 → 0,294 (z 0,5) | 0,293 → 0,301 (z 3,3) |
| % duerme refugio armado | 0,094 → 0,146 (z 3,2) | 0,094 → 0,140 (z 2,8) |
| % duerme refugio propio | 0,336 → 0,397 (z 1,6) | 0,336 → 0,389 (z 1,6) |
| mordidas | 11,3 → 11,6 (z 0,9) | 11,3 → 11,1 (z −0,5) |
| heridas | +0,9 (z 1,2) | +4,6 (z 4,8) |
| comidas | −17 (z −2,2) | −2 |

Con 10 duerme más en refugio armado (+55 %, la primera vez que se mueve claro), pero es 1 noche de cada 700 y el malestar no mejora: **apagada** por la regla. Con 50, peor. Candidata para vidas largas (el refugio se arma con los años).
**En vidas largas (2026-11-29):** SUENO_CUENTA=10, 128 pares × 2 tandas, 5 M ticks (runs 46297131382, 46297134368). Malestar 0,229 → 0,228 (z −0,7) / 0,227 → 0,228 (z 0,5); refugio armado 0,045 → 0,122 % (z 2,1) / 0,182 → 0,093 % (z −1,0): las tandas se contradicen; mordidas, heridas y hambre iguales. **Neutra: sigue apagada.** Que el lugar de dormir se aprenda no alcanza mientras casi nunca haya un refugio armado a mano cuando le agarra sueño.

### Diagnóstico de las mordidas (dg mord, dg lado) y QUEDO_CERCA (2026-11-29)

Métricas nuevas que solo miran (fuera de la referencia). Cada mordida se mira desde el paso anterior: dónde estaba al elegir, dónde estaba el predador que vio. 24 vidas × 1 M ticks, bosque con objetos:

- 60 mordidas por vida; 63 % de noche; **26 % dormida**.
- Despierta: **lo vio en el 82 % (mediana 95 %)**, lo olió en otro 5 %, nunca le llegó sin sentirlo; a distancia 1,2 en promedio. **Tenía escape en el 87 % (mediana 100 %).** No es el mundo.
- Qué hizo: **se quedó en el 52 % (mediana 58 %)**, se movió en el 31 % (casi todo acercándose o de costado), se alejó en el 0,5 %.
- Con el predador al lado (dg lado): unos **230 ticks por vida de 1 M**; p(quedarse) 0,39, p(alejarse) 0,45, igual en la primera y la segunda mitad de la vida. No aprende con los años.

Por qué: quedarse no tenía ningún átomo del vecindario, y los de los movimientos ven al predador con el mismo código que las espinas. QUEDO_CERCA (a quedarse, "me quedo a distancia 1–2 de X", cualquier tipo) **empeora**: p(quedarse) 0,39 → 0,49–0,52, porque "me quedo al lado de PELIGRO" lo aprende de las espinas, que no muerden. A MOVIL_PROPIA le sumé "me quedo a 1–2 de algo que se movió" (casilleros 29–30): p(quedarse) 0,37, igual. Las dos quedan **apagadas**.

**El límite es la experiencia:** unos 200 ticks al lado del predador y 55 mordidas por millón de ticks no alcanzan para aprender nada, se vea lo que se vea. Lo que queda: que la poca experiencia rinda más (repasar más las mordidas al dormir) o que el mundo dé más encuentros.
### REPASO_DOLOR (2026-11-29)

Al dormir, cada momento con dolor fuerte (r ≤ −DOLOR/2) se repasa N veces más, junto con los 2 pasos de antes. 24 vidas × 1 M: con N = 5 / 20, p(quedarse) con el predador al lado 0,39 → 0,38–0,41, mordidas 60 → 61 / 56, malestar 0,248 igual. **No cambia nada: apagada.** Por qué: el repaso trabaja recuerdo por recuerdo, sin huella. El paso de quedarse al lado se repasa con su propia recompensa, que no tiene dolor (la mordida llega en el paso siguiente). El dolor solo podría llegarle por V del estado siguiente, y el crítico propio no ve al predador (sus unidades del estado no tienen nada del vecindario). Lo que falta es que el crítico pueda anticipar el peligro, no repasar más.
### CRITICO_VECINDARIO: el crítico propio ve lo que hay alrededor (2026-11-29)

El crítico propio (alor) solo sumaba las unidades del estado, que no tienen nada del vecindario: no podía anticipar que tener al predador al lado anuncia dolor, y por eso el dolor no le llega al paso de quedarse. Llave: un término aparte del crítico, 16 rasgos genéricos (hay algo de tipo k a distancia 1 / 2, para cualquier tipo; algo que se movió a 1 / 2), sacados de las unidades de un átomo activas ("qué hay en el destino" y "me acerco a esto a distancia 2"). Entra en alor(), así que lo usan el TD despierto y el repaso del sueño por igual; aprende con el mismo δ y su propia huella, con el paso dividido por unidades + rasgos; con CRITICO_PROPIO='tabla' no hace nada. Guardado opcional (ecindario); 
etomar IDÉNTICO. Revisada por tres revisores adversariales (identidad, TD, reglas): la primera versión tenía el repaso ciego al término, el paso sin normalizar y deriva con 'tabla'; corregidas antes de medir.

24 vidas × 1 M: p(quedarse) con el predador al lado 0,39 → 0,36 / 0,38 (con MOVIL_PROPIA), malestar 0,248 → 0,257 / 0,260, heridas 92 → 99 / 101, mordidas 60 → 54 / 52. **No aprende a huir y empeora el resto: apagada.**

**Conclusión de esta vuelta:** las mordidas no se arreglan desde la mente con lo que vive hoy. Probadas siete llaves (ver que algo se mueve, el orden de la mordida, acostarse, lo vivido durmiendo, quedarse cerca, repasar el dolor, el crítico del vecindario): ninguna baja las mordidas. El límite es la experiencia: ~200 ticks al lado del predador y ~55 mordidas por millón de ticks. Lo que queda es del mundo (más encuentros, o un predador que se anuncie antes), y eso es una decisión de diseño.
### Más encuentros con el predador (2026-11-29)

¿Aprende a huir si practica más? Perillas del mundo que ya existían, 24 vidas × 1 M cada mundo (dg lado = despierta con el predador al lado; 1 y 2 = primera y segunda mitad de la vida):

| mundo | ticks al lado | mordidas | mord/1k pred≤2 | p(alejarse) 1 → 2 | p(quedarse) 1 → 2 | malestar |
|---|---|---|---|---|---|---|
| hoy (PREDADOR_HARTO=1500) | 228 | 60 | 81 | 0,45 → 0,45 | 0,39 → 0,40 | 0,244 |
| PREDADOR_HARTO=500 | 249 | 71 | 78 | 0,47 → 0,48 | 0,36 → 0,33 | 0,248 |
| PREDADOR_HARTO=200 | 328 | 87 | 76 | 0,47 → 0,46 | 0,37 → 0,38 | 0,245 |
| OLOR_PREDADOR=8 | 193 | 56 | 91 | 0,46 → 0,43 | 0,38 → 0,37 | 0,252 |
| las dos | 286 | 84 | 82 | 0,47 → 0,49 | 0,36 → 0,34 | 0,245 |

Con un 40 % más de práctica, p(alejarse) queda en 0,46–0,49 y no sube con los años. Más encuentros no lo vuelven aprendible y olerlo antes no lo ayuda. **No se cambia el mundo.** (La mano con sus rasgos hechos a mano llegaba a 15–31 mordidas por mil: lo que le falta a la propia no es experiencia sino algo en cómo arma y valora los rasgos del movimiento; queda abierto.)
### La mano no esquiva mejor: era la métrica (2026-11-29)

El mismo diagnóstico sobre la mano, 24 vidas × 1 M:

| | propia | mano con atajos | mano sin atajos |
|---|---|---|---|
| mordidas por vida | 60 | 68 | 63 |
| % del tiempo con el predador a ≤ 2 | 0,07 | 0,17 | 0,29 |
| mordidas/1k pred≤2 | 81 | 38 | 23 |
| ticks al lado (1.ª / 2.ª mitad) | 134 / 94 | 373 / 220 | 429 / 498 |
| p(alejarse) al lado (1.ª → 2.ª mitad) | 0,45 → 0,45 | 0,37 → 0,43 | 0,39 → 0,40 |
| se quedó en la mordida (despierta) | 52 % | 39 % | 35 % |

La mano recibe tantas mordidas como la propia, y con el predador al lado se aleja **menos**. Su mordidas/1k pred<=2 más bajo viene de que pasa 2,5–4 veces más tiempo cerca del predador: el divisor crece, no la esquiva. La propia mantiene más distancia y se lo cruza menos. **"La mano esquiva mejor" (65 contra 20 por mil, etapa 14) era un artefacto de la métrica**; para comparar mentes hay que mirar mordidas por vida. No hay rasgo de la mano que copiar. Ninguna de las dos aprende a alejarse cuando ya lo tiene al lado.
### Dónde se corta la cadena del techo (dg viga) y VIGA_CORTA (2026-11-30)

Diagnóstico (solo mira), 24 vidas × 1 M: lleva algo largo (largo ≥ 3) unos 3.300 ticks por vida, pero solo en el 0,27 % de esos ticks está mirando a algo alto con la punta también apoyada (0,5 % si cuenta girar): ~9 ticks por vida. En el mundo hay en promedio **0,28 pares** de soportes altos a 2 celdas en línea; apila ~1.500 veces por vida, pero arma pilas sueltas de 1. **El cuello son los dos soportes**, no la pieza ni la acción. (dg viga % apila con largo sale 0 porque se mide después del tick, cuando ya la soltó: métrica rota, no usar.)

VIGA_CORTA (física del mundo): una pieza de largo 2 apoyada en algo alto (pila de 2 o roca) queda como techo de 2 celdas, con un solo soporte; hoy la viga pide largo ≥ 3 y por eso siempre dos soportes. 256 pares × 200 k:

| | VIGA_CORTA | VIGA_CORTA + SUENO_CUENTA=10 |
|---|---|---|
| vigas por vida | 0,44 → 1,06 (z 10,2) | 0,44 → 1,05 (z 7,6) |
| techo final | 1,5 → 2,6 (z 7,7) | 1,5 → 2,6 (z 4,9) |
| % duerme techo | 0,001 → 0,012 (z 2,2) | 0,001 → 0,013 (z 2,7) |
| % duerme refugio armado | 0,094 → 0,110 (z 2,0) | 0,094 → 0,150 (z 3,5) |
| malestar | +0,001 (z 2,0) | +0,002 (z 0,9) |
| comidas | −1 | −20 (z −2,5) |

Techa más del doble, pero sigue durmiendo bajo techo en 1 de cada 8.000 noches y el malestar no mejora: **apagadas**. Con un soporte la viga deja de ser el cuello; lo que falta ahora es que le sirva: casi nunca está bajo su techo cuando duerme ni cuando llueve.
### ¿Le sirve su techo? (dg techo, 2026-11-30)

Diagnóstico (solo mira), 24 vidas × 1 M, mundo de hoy / con VIGA_CORTA:

| | hoy | VIGA_CORTA |
|---|---|---|
| con lluvia, hay algún techo en el mundo | 55 % | 80 % |
| con lluvia, techo a ≤ 3 celdas | 0,3 % | 1,3 % |
| con lluvia, bajo techo | 0,000 % | 0,03 % |
| al dormirse, techo más cercano | 29 celdas | 33 celdas |
| ticks bajo techo por vida | 4 | 251 |
| con lluvia, % del tiempo con frío (en general 25 %) | 37,5 % | 37,7 % |

**Arma el techo donde encuentra objetos y no vuelve**: queda a ~30 celdas de donde anda. La lluvia le cuesta (frío +13 puntos), así que el techo le serviría si estuviera ahí. El problema ahora es volver: la propia no tiene memoria de lugares. (dg mordidas dormida sale 0 porque la mordida la despierta antes de contarse: métrica rota; vale dg mord % dormida, 26 %.)

ATAJO_LUGARES=True sobre VIGA_CORTA (la memoria "lo que alivia esta necesidad está para allá", sacada en el paso 4d porque no regalaba nada), 256 pares × 200 k: distancia al techo al dormirse 25,7 → 24,8 (z −0,5), bajo techo con lluvia igual, malestar +0,003 (z 1,6). **No vuelve: apagada.** Esa memoria anota donde hubo un alivio grande de golpe (recompensa > UMBRAL_RECUERDO), y el techo alivia de a poco: nunca queda anotado.

**Sigue:** una memoria de lugares que aprenda de alivios lentos (el frío que no pasó bajo el techo), o refugios que se armen donde vive (decisión de diseño del mundo).
**Corrección (2026-11-30):** la prueba de ATAJO_LUGARES de arriba no podía dar nada: UMBRAL_RECUERDO = 1e9 deja la memoria de lugares sin anotar nunca nada. No muestra que la memoria no sirva.

### LUGAR_LENTO: memoria de lugares para alivios lentos (2026-11-30)

Cada paso, cada necesidad que se acercó a su equilibrio le suma g × lo que mejoró al lugar donde está (con TOPE_LUGAR y el desvanecimiento de siempre; lo que queda bajo 0,05 se borra). No dice qué es un techo: anota dónde le fue mejor. Con ATAJO_LUGARES=True la propia ve "hacia el lugar recordado de mi foco" (átomo 43). Contra VIGA_CORTA sola, 256 pares × 200 k:

| | g = 20 | g = 100 |
|---|---|---|
| al dormirse, techo más cercano | 25,7 → 27,8 (z 1,2) | 25,7 → 28,4 (z 1,4) |
| con lluvia, bajo techo | 0,009 → 0,012 % | 0,009 → 0,009 % |
| con lluvia, frío | 36,4 → 36,2 % | 36,4 → 36,3 % |
| % sed | −0,5 (z −1,0) | −1,2 (z −2,3) |
| heridas | +2,0 (z 2,2) | +2,8 (z 2,9) |
| malestar | −0,001 (z −0,7) | −0,002 (z −0,9) |

No vuelve al techo. Lo que la memoria aprende es el agua, que alivia mucho más seguido; el techo alivia poco y rara vez frente a todo lo demás. **Apagada.**

**Cierre de esta vuelta del refugio:** la cadena se corta en tres lugares a la vez: dos soportes (VIGA_CORTA lo arregla), volver al techo (ninguna memoria lo logra) y que el techo pese frente al resto de las necesidades. Lo más directo que queda es del mundo: que los objetos (y por tanto el techo) estén donde vive, o que la lluvia pese más. Decisión de diseño.
### El mundo para el refugio: más objetos, lluvia más fría (2026-11-30)

Perillas que ya existían, contra VIGA_CORTA sola, 256 pares × 200 k:

| | objetos ×3 (300 / 500) | FRIO_LLUVIA 0,2 → 0,4 | las dos |
|---|---|---|---|
| vigas por vida | 1,1 → 3,6 (z 15) | igual | 1,1 → 3,6 |
| % duerme refugio armado | 0,11 → 0,68 (z 20) | igual | 0,11 → 0,75 |
| con lluvia, bajo techo | 0,009 → 0,067 % (z 5,8) | 0,009 → 0,017 % | 0,009 → 0,079 % |
| al dormirse, techo más cercano | 26 → 32 celdas | 26 → 25 | 26 → 31 |
| con lluvia, frío | igual | 36 → 58 % | 36 → 58 % |
| malestar | +0,006 (z 2,9) | +0,009 (z 4,4) | +0,014 (z 6,5) |
| % hambre | +1,0 (z 2,4) | igual | +0,8 |

Con más objetos arma y usa más refugios (×6), pero por encontrárselos más, no por buscarlos: el techo más cercano al dormirse queda **más lejos** (26 → 32), y sigue siendo menos de 1 noche de cada 100. Una lluvia más fría no la manda a buscar techo: solo pasa más frío. **No se cambia el mundo.** Para que el refugio sea parte de su vida falta que lo busque cuando lo necesita, y eso no lo dio ninguna de las memorias ni de las llaves probadas.
### TECHO_RECUERDO: "hacia el último techo donde estuve" (2026-11-30)

Cada vez que está bajo techo anota ese lugar; la propia siente en cada movimiento "este va hacia el último techo donde estuve" (átomo de movimiento 31). No le dice que vaya: es un rumbo, igual en todo el mapa, y aprende sola si le sirve. Contra VIGA_CORTA sola, 256 pares × 200 k (Actions 46461950106):

| | A | B | z |
|---|---|---|---|
| ticks bajo techo por vida | 16,6 → 32,2 | ×1,9 | 2,8 |
| al dormirse, techo a ≤ 3 | 0,47 → 0,59 % | | 3,1 |
| al dormirse, techo más cercano | 26,8 → 26,3 | | −2,3 |
| % duerme techo | 0,008 → 0,021 | | 2,9 |
| con lluvia, bajo techo | 0,007 → 0,017 % | | 2,1 |
| con lluvia, frío | 35,9 → 35,8 % | | −0,6 |
| malestar | +0,001 | | 1,7 |
| % sed / crudas < 0,15 | +0,24 / +0,25 | | 2,1 / 2,2 |

**Es la primera llave que la hace volver** (duplica el tiempo bajo techo y lo usa más al dormirse), pero en números absolutos es nada: 1 noche de cada 5.000 y el frío con lluvia igual. Paga un poco de sed. **Apagada.** Lo que muestra: con un rumbo el techo sí se aprende; lo que falta es que haya techo cerca y que pese frente al resto (el agua y la comida mandan).

**Con el techo más pesado (2026-11-30).** Lluvia el doble de fría (`FRIO_LLUVIA` 0,2 → 0,4), con y sin más objetos (300 / 500), TECHO_RECUERDO contra sin ella, 256 pares × 200 k (Actions 46463267118 y 46463289032):

| | lluvia fría | lluvia fría + objetos ×3 |
|---|---|---|
| ticks bajo techo | 23,7 → 14,9 (z −0,9) | 167 → 198 (z 1,0) |
| con lluvia, bajo techo | 0,014 → 0,008 % | 0,099 → 0,121 % (z 1,0) |
| al dormirse, techo a ≤ 3 | 0,41 → 0,43 % | 1,99 → 2,19 % (z 1,2) |
| con lluvia, frío | 58,3 → 58,4 % | 57,9 → 57,9 % |
| malestar | 0,000 (z 0,5) | −0,003 (z −2,1) |
| desmayos | +0,0 | −1,5 (z −3,0) |

Con la lluvia más fría el rumbo deja de servir (la vuelta al techo de la primera medición desaparece): pasar más frío no le enseña a buscar el techo. Con más objetos baja algo el malestar y los desmayos, pero no por el techo (bajo techo y frío con lluvia no cambian de forma clara) y con z −2 en una sola tanda no se confirma. **Sigue apagada.** El techo no pesa más por enfriar más la lluvia: el frío se reparte en muchos ticks chicos y el alivio de llegar al techo queda lejos en el tiempo y en el espacio.

### REPASO_ATRAS: el sueño repasa el día hacia atrás (2026-11-30)

Hasta acá el sueño repasa momentos del día al azar (más los de alivio o dolor fuerte): el valor de "llegué al techo y se me pasó el frío" retrocede un paso por repaso y una cadena de 30 pasos no se completa nunca. En los animales el hipocampo repasa el camino **al revés**, desde la recompensa hacia atrás: así el valor viaja por todo el trayecto en una pasada. `REPASO_ATRAS = N` agrega, después del repaso de siempre, N pasadas por el día entero del último momento al primero. 256 pares × 200 k cada una:

| | VIGA_CORTA, N=1 | VIGA_CORTA, N=1 + TECHO_RECUERDO | mundo de hoy, N=1 (otra semilla) | mundo de hoy, N=2 |
|---|---|---|---|---|
| malestar | −0,006 (z −2,9) | −0,006 (z −3,2) | −0,003 (z −1,2) | −0,005 (z −2,5) |
| % hambre | −0,9 (z −2,2) | −0,9 (z −2,3) | −0,5 (z −1,2) | −0,9 (z −2,2) |
| % sed | −0,9 (z −2,1) | −1,0 (z −2,2) | −0,3 (z −0,7) | −0,6 (z −1,3) |
| desmayos | −1,5 (z −2,3) | −1,7 (z −2,7) | −1,0 (z −1,4) | −0,7 (z −1,1) |
| heridas | +2,3 (z 2,9) | +2,3 (z 2,8) | +2,7 (z 3,0) | +3,8 (z 4,2) |
| V | +0,22 (z 11) | +0,21 (z 10) | +0,20 (z 9) | +0,32 (z 15) |
| techo (bajo techo, con lluvia) | igual | igual | | |

(Actions 46466755567, 46466774501, 46468049863, 46468071152.) El valor sí viaja (V sube claro en todas), y las cuatro tandas apuntan para el mismo lado: menos malestar, hambre, sed y desmayos, a cambio de ~7–11 % más heridas. Pero con otra semilla la mejora se achica a z −1,2: **no se confirma, queda apagada por ahora.** Al techo no lo cambia: el día que se repasa (3.000 momentos) casi nunca incluye haber llegado a un techo, así que no hay camino que repasar. Lo que conviene ahora es medirla en vidas largas (5 M), donde el repaso tiene años para juntar.

**En vidas largas (2026-11-30):** `REPASO_ATRAS=1` contra sin ella, mundo de hoy, 128 pares × 5 M (Actions 46469590842):

| | sin | con | z |
|---|---|---|---|
| malestar | 0,229 | 0,233 | 1,3 |
| malestar años 1–4 | 0,321 / 0,265 / 0,247 / 0,238 | −0,004 / −0,001 / −0,005 / −0,004 | −1,2 a −1,6 |
| malestar años 20–50 | ~0,226 | +0,005 a +0,014 | hasta 2,3 |
| % hambre | 8,2 | 9,1 | 1,2 |
| heridas | 311 | 333 (+7 %) | 3,5 |
| desmayos | 175 | 208 | 1,4 |

Ayuda un poco al principio (lo que se vio en 200 k) y empeora un poco de grande: en una vida larga el repaso hacia atrás no suma, y las heridas suben igual. **Apagada, confirmado.** Repasar al revés hace viajar el valor, pero el día de hoy no tiene el camino al techo para repasar: el refugio sigue sin aparecer.

### TECHO_CERCANO: rumbo al techo recordado más cercano (2026-11-30)

Como TECHO_RECUERDO, pero recuerda todos los techos donde estuvo (hasta 32); si vuelve a uno y ya no la tapa, lo olvida. El rumbo va al más cercano de los recordados. 256 pares × 200 k (Actions 46477050115, 46477068356):

| | VIGA_CORTA | VIGA_CORTA + objetos ×3 |
|---|---|---|
| ticks bajo techo | 16,6 → 28,2 (z 1,9) | 107 → 183 (z 3,3) |
| con lluvia, bajo techo | 0,007 → 0,014 % (z 1,7) | 0,071 → 0,119 % (z 3,0) |
| al dormirse, techo a ≤ 3 | 0,47 → 0,58 % (z 3,0) | 1,73 → 2,10 % (z 2,8) |
| con lluvia, frío | igual | 36,0 → 35,7 % (z −1,5) |
| malestar | +0,001 (z 1,8) | +0,003 (z 2,4) |
| % hambre / crudas < 0,15 | +0,1 / +0,3 (z 2,2) | +0,5 (z 2,1) / +0,8 (z 2,7) |

Vuelve al techo más que con TECHO_RECUERDO (con objetos ×3, +70 % de tiempo bajo techo y bajo techo con lluvia), y el frío con lluvia baja apenas, pero el viaje le cuesta comida: el malestar sube. **Apagada.** El techo sigue pesando menos que lo que pierde por ir hasta él: un refugio sirve si está donde vive, no a 30 celdas.

### HOGAR: rumbo a su zona (2026-11-30)

Su zona es un promedio lento de por dónde anda (se corre `HOGAR` × la distancia cada tick); a más de 3 celdas la propia siente en cada movimiento "este va hacia mi zona" (átomo de movimiento 32). La idea: con "llevo algo" y "voy hacia mi zona" podría aprender sola a techar donde vive. Con objetos ×3 y VIGA_CORTA, 256 pares × 200 k (Actions 46478524245, 46478544875):

| | HOGAR = 0,001 | HOGAR = 0,0001 |
|---|---|---|
| vigas / techo final | +0,2 / +0,4 (z 1) | igual |
| % duerme techo | 0,080 → 0,052 (z −1,6) | 0,080 → 0,042 (z −2,2) |
| % duerme refugio armado | igual | 0,74 → 0,65 (z −2,2) |
| al dormirse, techo más cercano | 31 → 33 | igual |
| % sed | +2,5 (z 4,9) | +1,1 (z 2,1) |
| crudas < 0,15 | +1,3 (z 2,5) | +1,3 (z 2,6) |
| malestar | +0,004 (z 1,8) | +0,005 (z 2,5) |

No techa donde vive y duerme menos bajo techo; el tirón hacia la zona la aleja del agua (sed +2,5). **Apagada.**

## El mapa de Fran: avatar en el visor (2026-11-30)

Fran entra al mundo como una persona (azul en el visor). No es parte de la vida de Angri: no se guarda con la mente, y sin `--fran` todo sigue igual bit a bit.

    angri vivir --carpeta DIR --fran --ritmo 20     # la vida a 20 ticks por segundo, con Fran adentro
    angri visor --carpeta DIR                        # http://127.0.0.1:8080

En el visor: flechas o WASD para moverse, clic en el mapa para ir ahí, **C** (o el botón) deja una fruta donde está Fran, y dos botones de palabra arman una frase. Las palabras son 8 sílabas sin significado (ba, ki, mu, to, le, sa, no, pi = las 8 palabras que ya oye del maestro): Angri oye la frase si está despierta y a 6 pasos o menos, por el mismo oído que al maestro. Qué significa cada una lo tiene que aprender ella, de lo que pase después de oírla.

Cómo viaja: el visor recibe `POST /orden` (solo "mover dx dy", "ir x y", "comida", "decir p1 p2") y la agrega a DIR/entrada.txt; `vivir --fran` la lee y la borra cada 10 ticks, y suma `"fran"` a la foto. Sin `--ritmo` la vida corre a toda máquina (cientos de miles de ticks por segundo) y Fran no llega a hacer nada: para estar con ella hace falta el ritmo humano.

Probado a mano (vida nueva en bosque con objetos): se mueve, deja la fruta en la celda y la frase llega al oído (`fran_dichas`, `fran_dadas` en la foto). Angri todavía no ve a Fran: solo ve la fruta y oye las palabras. Que la vea es lo primero de la 15 (imitación).

## Etapa 15, imitación: el mayor (2026-11-30)

Primer paso de la imitación: un **mayor** en el bosque (`MAYOR = True`, apagada por defecto). Es parte del
mundo, no de la mente: la mitad de los ticks da un paso; si huele comida a ≤ `MAYOR_OLFATO` (8) pasos va
hacia ella y se queda encima (no la come: la señala); si no, camina al azar. Tiene su propio azar, así que
el resto del mundo sale igual. Angri lo ve (si está a la vista) con dos átomos de movimiento nuevos de la
propia: **"me acerco al mayor"** y **"voy para donde fue el mayor en su último paso"**. Nadie le dice que
seguirlo sirve: si sirve, lo tiene que aprender del malestar.

Medido en Actions, 256 pares × 200.000 ticks, bosque con objetos, dos semillas (runs 46495908953 y
46495925620):

| métrica | sin mayor | con mayor (tanda 1) | tanda 2 |
|---|---|---|---|
| malestar | 0,293 | 0,295 (z 0,6) | 0,295 (z 1,0) |
| % hambre | 19,3 / 19,2 | 19,5 (z 0,6) | 19,4 (z 0,5) |
| comidas | 1143,5 | 1139,4 (z −0,5) | — |
| heridas | 34,3 / 34,1 | 33,5 (z −0,9) | 36,0 (z 2,0) |

**Neutro: apagada.** Por qué, a ojo: el mayor arranca donde Angri pero camina por su cuenta y casi
nunca está a la vista; cuando está, "hacia el mayor" dice lo mismo que "hacia la comida", que Angri ya
ve. Para que imitar valga, el mayor tendría que hacer algo que Angri no ve sola (ir a comida que está
lejos, esquivar al predador, usar un techo) y andar cerca de ella. Cabecera del guardado: 6.

### MAYOR_CERCA: el mayor anda cerca y la lleva a comida que ella no huele (2026-11-30)

El primer mayor casi nunca estaba a la vista (Angri ve a 2 pasos). Ahora, con `MAYOR_CERCA = 6`, el mayor
no se aleja de Angri más de 6 pasos (si está más lejos vuelve hacia ella) y ella lo **oye** a esa distancia
aunque no lo vea; con `MAYOR_OLFATO = 12` huele comida al doble que ella (`OLFATO = 6`). Así hace algo que
Angri no ve sola: ir hacia comida lejana. Los átomos son los mismos ("me acerco al mayor", "voy para donde
fue"). El mayor no come ni toca nada: sin esos átomos la vida de Angri sería idéntica, así que lo que
cambia viene de que aprendió a seguirlo.

256 pares × 200.000 ticks, bosque con objetos, dos semillas (runs 46506500385 y 46506519003):

| métrica | sin mayor | tanda 1 | tanda 2 |
|---|---|---|---|
| malestar | 0,293 | 0,283 (z −5,2) | 0,284 (z −5,0) |
| % hambre | 19,3 / 19,2 | 14,7 (z −11,6) | 14,8 (z −11,2) |
| % cruda < 0,15 | 27,4 / 27,5 | 24,3 (z −6,2) | 24,7 (z −5,8) |
| comidas | 1143 / 1134 | 1162 (z 2,4) | 1156 (z 2,7) |
| desmayos | 16,8 | 15,4 (z −2,2) | 15,5 (z −2,0) |
| heridas | 34,3 / 34,1 | 38,0 (z 4,3) | 39,5 (z 5,6) |

**Primera vez que aprende de otro: hambre −4,5 puntos.** Costo: heridas +11–16 % (siguiéndolo pisa
más espinas). Queda **apagada por defecto** hasta decidir si el mayor pasa a ser parte fija del mundo.

### MAYOR_TECHO: el mayor la lleva al techo cuando llueve (2026-11-30)

Con lluvia o de noche, el mayor va al techo o a la cueva más cercano (a ≤ `MAYOR_TECHO` = 15 pasos) y se
queda; si Angri quedó a más de `MAYOR_CERCA` pasos, la espera. Medido contra el mayor de `MAYOR_CERCA`
(así se ve solo lo que suma el techo), 256 pares × 200.000 ticks, dos semillas (runs 46511250517 y
46511267455):

| métrica | sin techo | tanda 1 | tanda 2 |
|---|---|---|---|
| malestar | 0,283 / 0,284 | 0,288 (z 3,0) | 0,284 (z 0,2) |
| % hambre | 14,7 / 14,8 | 16,9 (z 6,1) | 16,1 (z 3,6) |
| % frío | 23,6 / 23,5 | 23,4 (z −1,6) | 23,4 (z −0,9) |
| % en la cueva | 0,23 / 0,20 | 0,61 (z 5,3) | 0,47 (z 6,0) |
| lluvia: % bajo techo | 0,000 | 0,003 | 0,001 |

**Empeora: apagada.** Lo sigue a la cueva (el doble o el triple de tiempo ahí), pero casi no hay techos a
15 pasos (hay techo cerca en ~20 % de las lluvias y bajo techo queda ~0 %), así que el refugio es la
cueva, que no abriga más que el bosque. Y mientras el mayor va al refugio no la lleva a la comida: más
hambre. Lo mismo que con las llaves del refugio: el techo no le conviene en este mundo, aunque alguien
le muestre el camino.

### MAYOR_HUYE: el mayor se aleja del predador (2026-11-30)

Con el predador despierto a ≤ `MAYOR_HUYE` = 4 pasos, el mayor se aleja de él antes que nada. Si Angri
aprende "voy para donde fue el mayor", tendría que escapar antes. Medido contra el mayor de `MAYOR_CERCA`,
256 pares × 200.000 ticks, dos semillas (runs 46518912287 y 46518930171):

| métrica | sin huir | tanda 1 | tanda 2 |
|---|---|---|---|
| malestar | 0,283 / 0,284 | 0,283 (z 0,4) | 0,284 (z 0,0) |
| mordidas | 11,0 / 10,7 | 11,2 (z 0,6) | 10,1 (z −2,0) |
| mordidas/1k pred ≤ 2 | 69,9 / 66,1 | 70,3 (z 0,2) | 65,3 (z −0,2) |
| mordida despierta: se alejó | 0,6 / 0,3 % | 0,2 % | 0,2 % |

**Neutra: apagada.** Las tandas se contradicen y por tick cerca del predador no cambia nada; al morderla
sigue sin alejarse (≤ 0,6 %). Encuentros con el predador hay pocos (~11 mordidas por vida), y el mayor
huyendo da un paso cada dos ticks: es una señal rara y llega tarde. Mismo límite que las siete llaves de
las mordidas: poca experiencia.

### MAYOR_HASTA: crecer con el mayor y después vivir sola (2026-11-30)

¿Le enseña algo que dura, o solo la hace depender? Con `MAYOR_HASTA = 300000` el mayor (`MAYOR_CERCA=6`,
`MAYOR_OLFATO=12`) la acompaña los primeros 300.000 ticks y después se va para siempre. Se mide el último
20 % de una vida de 500.000 (ticks 400.000–500.000, sola hace 100.000) contra una que nunca lo tuvo.
Métricas nuevas `% hambre final` y `comidas final` (solo salen con la llave). 256 pares × 500.000 ticks,
dos semillas (runs 46542016723 y 46542030876):

| métrica | nunca lo tuvo | tanda 1 | tanda 2 |
|---|---|---|---|
| % hambre (vida entera) | 13,7 / 13,6 | 11,9 (z −6,0) | 12,2 (z −4,5) |
| **% hambre final (ya sola)** | 9,0 / 8,9 | **10,5 (z 3,0)** | **10,7 (z 3,1)** |
| mal. final | 0,231 / 0,232 | 0,237 (z 2,7) | 0,238 (z 2,8) |
| comidas final | 476 / 471 | 469 (z −1,5) | 467 (z −0,7) |
| heridas | 63,0 / 63,8 | 64,9 (z 1,4) | 66,4 (z 2,1) |

**Depende de él.** Mientras está, come mejor (en la vida entera tiene menos hambre); cuando se va, queda
**peor** que la que nunca lo tuvo: +1,5 / +1,8 puntos de hambre. Lo que aprendió fue "seguí al mayor", no
dónde está la comida: los 300.000 ticks que la llevó fueron ticks que no practicó buscar sola. Para que la
imitación enseñe hace falta otra cosa: que lo que hace al seguirlo le quede en los átomos propios (por
ejemplo, que el mayor la ayude cada vez menos, o que aprenda de lo que encuentra y no de quién la llevó).

### MAYOR_RETIRA: la ayuda se retira de a poco (2026-11-30)

Como un andamio: con `MAYOR_RETIRA = True` el mayor va hacia la comida con probabilidad 1 − t/`MAYOR_HASTA`
(al nacer siempre, cerca del tick 300.000 casi nunca: camina al azar) y después se va. Misma prueba que
`MAYOR_HASTA`, 256 pares × 500.000 ticks, dos semillas (runs 46563245566 y 46563258189):

| métrica | nunca lo tuvo | tanda 1 | tanda 2 |
|---|---|---|---|
| % hambre (vida entera) | 13,7 / 13,6 | 13,3 (z −1,3) | 13,2 (z −1,1) |
| **% hambre final (ya sola)** | 9,0 / 8,9 | **10,2 (z 2,4)** | **10,6 (z 2,8)** |
| mal. final | 0,231 / 0,232 | 0,236 (z 2,3) | 0,238 (z 2,5) |

**No arregla la dependencia: apagada.** Ya sola queda igual de mal que con el mayor que se va de golpe
(+1,2 / +1,8 puntos), y mientras está ayuda menos. Así que el daño no es solo "no practicó buscar": la
ayuda que baja también le deja menos práctica. Sospecha (sin medir): la mente se arma alrededor del mayor
(unidades del banco y pesos con "me acerco al mayor" / "voy para donde fue") y cuando él falta esas
piezas no sirven y tardan en reciclarse. Lo próximo sería que lo vivido al seguirlo quede en sus átomos
propios de comida y lugar, no en los del mayor.

### Diagnóstico: ¿la mente se arma alrededor del mayor? (2026-12-01)

`dg mayor` (solo con `MAYOR_HASTA`): unidades del banco con "me acerco al mayor" o "voy para donde fue",
qué % del |w| del banco se llevan y el peso de los dos átomos solos, al irse el mayor (tick 300.000) y al
final (500.000). 128 pares, misma prueba que `MAYOR_HASTA` (run 46570205418):

| | al irse | al final (sola hace 200.000) |
|---|---|---|
| unidades del banco con átomos del mayor | 504 de 4.096 (12 %) | 183 (4,5 %) |
| % del \|w\| del banco | 16,7 % | 11,9 % |
| \|w\| "me acerco al mayor" / "voy para donde fue" | 0,22 / 0,17 | igual (congelados) |

**Sí: la mente se arma alrededor de él**, y es una de las piezas que más pesa (los dos átomos solos pesan
~5 veces el átomo promedio, 0,047). Cuando se va, se recicla despacio: 200.000 ticks después quedan 183
unidades que ya no se pueden prender, y que siguen llevándose el 12 % del peso del banco.

Pero ojo con la conclusión: una unidad que no se prende **no vota**, así que esas 183 no le tuercen las
decisiones; solo ocupan lugar (4,5 % del banco). Eso parece poco para explicar +1,1 a +1,8 puntos de
hambre. Lo más probable es que el daño esté en lo que **no** aprendió: mientras lo seguía, el 12–17 % de
la mente y el crédito de cada comida se iban a "seguí al mayor" en vez de a sus átomos de comida y lugar.
Para probarlo: reciclar las unidades del mayor apenas se va (si no cambia nada, el daño no es el lugar
ocupado) y mirar el peso de los átomos de comida al irse contra la que nunca lo tuvo.

### MAYOR_RECICLA y el peso de la comida: dónde está el daño (2026-12-01)

Dos pruebas a la vez, 256 pares × 500.000 ticks, dos semillas (runs 46650529341 y 46650546801), contra la
que nunca tuvo mayor:

1. **`MAYOR_RECICLA`**: cuando el mayor se va (tick 300.000) se reinician ya todas las unidades del banco
   con sus átomos (~500). Ya sola: hambre final +1,7 / +1,6 puntos (z 3,7 / 2,7), igual que sin reciclar
   (+1,1 a +1,8). **El lugar ocupado no es el problema**: apagada.
2. **`dg mayor |w| comida`**: peso medio de los átomos de comida ("comida en el destino" y "me acerco a
   comida a distancia d"):

| | nunca lo tuvo | creció con el mayor |
|---|---|---|
| al irse el mayor | 0,101 / 0,104 | **0,084 / 0,084 (−17 %, z −7,5 / −7,6)** |
| al final (sola hace 200.000) | 0,119 / 0,122 | 0,109 / 0,113 (−8 %, z −4,0 / −3,3) |

**Confirmado: el daño está en lo que no aprendió.** Mientras lo seguía, el crédito de cada comida se lo
llevaban "me acerco al mayor" y "voy para donde fue" (los dos pesan el doble que los de comida), y sus
átomos de comida crecieron 17 % menos. Cuando él se va los recupera, pero despacio: 200.000 ticks después
todavía le falta la mitad. Es el clásico efecto de "bloqueo" (Kamin, 1969): si ya hay una señal que
predice la comida, la segunda no aprende.

Lo que sigue: que seguirlo no le robe el crédito a lo que ve. Ideas (sin medir): que los átomos del mayor
aprendan con un paso más chico, o que el crédito de cada movimiento se reparta entre los átomos activos
sin que uno fuerte se lo lleve todo.

### CREDITO_PROPIO: cada unidad aprende como si eligiera sola (2026-12-01)

Para el bloqueo: en el actor de la propia, cada unidad de movimiento aprende con [a está entre los suyos]
− Σ π de los suyos, donde π es la elección de **todas** juntas. Si una (el mayor) ya casi asegura el
movimiento, a las demás (la comida) no les queda gradiente. Con `CREDITO_PROPIO` cada unidad de movimiento
resta lo que **ella sola** haría (su peso en sus k movimientos, 0 en el resto): no hay bloqueo. Es un
cambio general de la mente, así que se midió primero sin mayor.

Sin mayor, 256 pares × 200.000 ticks, dos semillas (runs 46661774742 y 46661792138):

| métrica | base | tanda 1 | tanda 2 |
|---|---|---|---|
| malestar | 0,293 | 0,288 (z −2,5) | 0,288 (z −2,8) |
| % hambre | 19,3 / 19,2 | 18,1 (z −2,9) | 18,0 (z −2,9) |
| comidas | 1144 / 1134 | 1101 (z −4,8) | 1108 (z −3,1) |
| **heridas** | 34,3 / 34,1 | **44,8 (z 9,4)** | **44,9 (z 10,1)** |

Con el mayor que se va (ambos brazos con la llave; run 46661810697, 256 × 500.000):

| métrica | nunca lo tuvo | creció con el mayor |
|---|---|---|
| % hambre final (ya sola) | 10,9 | 13,2 (z 3,4) |
| \|w\| comida al irse | 0,090 | 0,083 (−8 %, z −2,3; antes −17 %) |
| % hambre (vida entera) | 13,4 | 13,2 (z −0,5; sin la llave el mayor bajaba 1,5–1,8) |

**Apagada.** Sin mayor baja un poco el malestar pero con +31 % de heridas (z ~10): cada unidad aprende sola
y ninguna "se calla" cuando otra ya decide, así que las que empujan hacia espinas no se corrigen entre
sí. Con el mayor achica el bloqueo a la mitad (−8 % contra −17 % de peso de la comida), pero no arregla la
dependencia (ya sola +2,3 puntos de hambre) y se pierde lo que el mayor ayudaba mientras estaba. El
bloqueo del actor era parte de la historia, no toda: queda mirar el crítico (al predecir la comida por el
camino del mayor achica el error de cada comida).

### Diagnóstico del crítico y cierre de la etapa 15 (2026-12-01)

`dg sorpresa al comer` (solo con `MAYOR_HASTA`): δ medio del tick en que come y del siguiente, con el
mayor (t < 300.000) y ya sola (último 20 %). 256 pares × 500.000 ticks (run 46667437655):

| | nunca lo tuvo | creció con el mayor |
|---|---|---|
| sorpresa al comer, con el mayor | 0,195 | 0,205 (z 1,7) |
| sorpresa al comer, ya sola | 0,256 | 0,259 (z 0,3) |

**El crítico no es:** la comida la sorprende igual (o algo más) con el mayor. El crédito llega igual de
grande; lo que pasa es que en el actor se lo quedan los átomos del mayor (bloqueo por saturación de la
política, ver `CREDITO_PROPIO`), y la regla que lo produce es la misma que frena a las señales que
empujan hacia las espinas.

**Cierre de la etapa 15 (imitación):** Angri imita sin que nadie le diga que sirve. Con un mayor cerca
que huele comida más lejos (`MAYOR_CERCA`) aprende a seguirlo y come mejor (hambre −4,5 puntos, z −11).
Pero **no aprende de él**: cuando se va, queda peor que la que nunca lo tuvo (+1,5 puntos de hambre),
porque mientras lo seguía sus átomos de comida aprendieron 17 % menos. Probado y apagado: que se vaya de
golpe o de a poco (`MAYOR_RETIRA`), reciclar lo armado alrededor de él (`MAYOR_RECICLA`), crédito por
unidad (`CREDITO_PROPIO`, heridas +31 %). El mayor que lleva al techo (`MAYOR_TECHO`) o huye del predador
(`MAYOR_HUYE`) no sirvió. Todo queda apagado por defecto; el mundo no cambia.

## Etapa 16, paso 1: el visor como chat con Fran (2026-12-01)

Con `angri vivir --fran` Fran pasa a ser el maestro:

- **El maestro automático se calla** (`MAESTRO_CALLADO`, lo prende `--fran`; en `comparar` está apagado
  y la vida no cambia). Lo que Angri oye, lo oye de Fran.
- **Arreglo:** hasta ahora las frases de Fran no le enseñaban nada. El oído aprende el significado viendo
  dónde aparece la cosa de la frase, y las de Fran llegaban sin cosa. Ahora si Fran dice "comida norte",
  la cosa es la comida (como con el maestro automático: el maestro sabe de qué habla; Angri no).
- **El visor como chat:** los botones son las 8 palabras en español ("comida", "cama", "novedad",
  "norte", "sur", "este", "oeste", "che"), según el significado de esa vida, y abajo está **lo que
  entiende**: para cada palabra, la dirección que cree que dice, con qué probabilidad (azar = 25 %) y
  cuántas veces la verificó, más su confianza en lo que le dicen.

Probado a mano en el visor (bosque con objetos, 20 ticks/s): con 25 frases verdaderas de "comida +
dirección", en ~2.000 ticks "oeste", "este" y "norte" ya apuntaban a su dirección (0,33 contra 0,25).
Las palabras de cosa también juntan una dirección (es cómo funciona el oído desde la etapa 6: cada palabra
de la frase aprende hacia dónde apareció la cosa). No se mide con `comparar`: Fran no está en esas vidas.

## Etapa 16, paso 2: Angri le habla a Fran (2026-12-03)

Con `angri vivir --fran`, Angri tiene **boca**: la `Habla` de las etapas 7-8 (si la vida venía sin boca, se
la da al arrancar). No se le programa qué decir: aprende igual que en la etapa 8, **escuchando primero**.
Cada vez que Fran le dice una frase, asocia lo que siente en ese momento (su necesidad más urgente) con las
palabras de cosa que oyó ("comida", "cama", "novedad"). Cuando no ve lo que necesita y alguna palabra pasa
`UMBRAL_ESCUCHA` (0,2) para lo que siente, la dice (con `PROB_HABLA` por tick y a lo sumo una vez cada
`VENTANA_HABLA` ticks). Si nadie le habló nunca, no dice nada.

- **Consecuencia:** lo que dice significa lo que *Fran* le enseñó sin querer. Si Fran le dice "comida"
  cuando ella tiene hambre, va a pedir "comida" con hambre. Si se lo dice cuando está cansada, "comida" pasa
  a ser lo que dice cuando está cansada. Probado con un script que le habló una sola vez, justo cansada: a
  partir de ahí dijo "comida" cada ~30 ticks cada vez que se cansaba.
- **Visor:** "Lo que te dice" (sus últimas 8 palabras, en amarillo las recientes) y, para cada palabra que
  puede decir, con qué necesidad la asocia y cuánto (la barra marca el umbral 0,2).
- Contestarle es lo de siempre: decirle una frase o dejarle fruta. Lo que pase después (si se le alivia la
  necesidad) todavía no le enseña nada a la boca (`ESCUCHA_ALIVIO` está apagado).
- Solo con `--fran`: la referencia no cambia y no se mide con `comparar` (Fran no está en esas vidas).

**`--maestro` (2026-12-03):** con `vivir --fran --maestro` el maestro automático no se calla: le habla de
fondo y contesta lo que ella pide (como en la etapa 8), y Fran se mete cuando quiere. Probado: a los
~130 ticks de retomar ya asociaba "comida" con el hambre (0,94) y la pedía cada ~30 ticks. Además el visor
pide la foto cada 16 ms con Fran (antes 250) y con `--ritmo 60 --foto 0.016` se ve fluido (en la PC da ~50
ticks por segundo: el resto se va en escribir la foto).

**Cierre de la etapa 16 (2026-12-03):** Angri entiende a Fran y le habla. El paso 3 pensado (que el alivio
después de pedir le enseñe a la boca) no se hizo: es `ESCUCHA_ALIVIO`, ya medido en la etapa 9 (pide bien
41 %, azar 33 %, sin vivir mejor; el alivio llega mezclado con todo lo demás que le pasa), y la etapa 9
también mostró que lo que la ayuda es oír más palabras, no pedir bien.

## Etapa 17: mundo más grande (2026-12-03)

`BOSQUE_ANCHO`/`BOSQUE_ALTO` ya existían, pero a 256×256 el bosque tenía lo mismo que a 64×64 (10 frutales,
6 claros, 45 espinas, 1 río, 1 predador) perdido en 16 veces más área: una vida de 200.000 ticks pasaba 89 %
con hambre y 99 % en malestar alto. Ahora el bosque **escala con el área** (`escala()` = área / 64², redondeada;
1 en 64×64, donde todo queda igual bit a bit):

- **Paso 1:** árboles, claros, charcos, espinas, rocas con cuevas, novedades, objetos y comida (inicial y tope)
  ×escala; también las oportunidades por tick de que brote comida, aparezca una novedad o caiga un objeto.
- **Paso 2, más animales:** un predador por cada 64×64 (`otros`, cada uno con su cueva lejos de donde nace
  Angri y la misma regla del de siempre). Angri los ve, huele y oye igual. **Ética:** si cualquiera muerde,
  todos quedan hartos (`PREDADOR_HARTO`): no hay mordidas en cadena, como con uno solo. `otros` se guarda
  solo si hay: las vidas de antes cargan igual; guardar/retomar a 256×256 da idéntico.
- **Paso 3, agua:** un río cada ~64 columnas: el mundo es un mosaico de franjas bosque | río | llanura (4 a
  256×256), y los claros salen en todo el bosque. Todos los ríos crecen juntos.

256 pares × 1 M de ticks (GitHub Actions), 64×64 (A) contra 256×256 (B), bosque con objetos:

| | A | B: pasos 1 (un río, un predador) | z | B: pasos 1-3 | z |
|---|---|---|---|---|---|
| malestar | 0,242 | 0,281 | 16 | **0,259** | 10 |
| % hambre | 10,5 | 14,7 | 11 | 16,3 | 15 |
| % sed | 11,0 | 23,1 | 21 | **12,6** | 5,5 |
| desmayos (hambre / sed) | 25 / 14 | 55 / 77 | | 53 / 14 | |
| % malestar alto | 9,7 | 22,2 | 20 | 13,8 | 10 |
| mordidas | 50 | 3 | −18 | 81 | 11 |
| distancia a la comida | 5,7 | 7,0 | | 7,3 | 22 |
| malestar año 1 / 5 / 10 | 0,322 / 0,231 / 0,222 | | | 0,347 / 0,248 / 0,231 | |

- El río único era lo que más costaba (sed ×2, desmayos por sed ×5): con los 4 ríos la sed vuelve casi a la
  del mundo chico.
- Sigue costando más que el chico: más hambre (la comida le queda más lejos) y más mordidas (más predadores
  donde camina). La diferencia se achica con los años (malestar +0,025 el año 1, +0,009 el año 10): aprende el
  mundo grande, más despacio.
- Ninguna vida trabada, el malestar nunca toca el tope.
- No es una pieza de la mente: es el mundo. Al principio quedó opcional (64×64 por defecto); ver la línea de abajo.

**Por defecto desde el 2026-12-03:** `BOSQUE_ANCHO = BOSQUE_ALTO = 256` (las pruebas bit a bit siguen en 64×64:
tienen su config propia). `MUNDO` sigue en `'grilla'`, así que para el bosque hay que pedirlo
(`MUNDO=bosque OBJETOS=True`); la vida del i5 (`deploy/angri.service`) nace así. Ojo al comparar con
mediciones viejas: `MUNDO=bosque` ahora es 256×256; para el de antes, `BOSQUE_ANCHO=64 BOSQUE_ALTO=64`.

## Etapa 18: la PC como cuerpo, paso 1: pensar da sueño (2026-12-03, prendido)

Idea: interocepción de la máquina. **No** se usa la temperatura real de la CPU: el i5 calienta por su cuenta y
Angri sentiría un malestar que no puede cambiar (indefensión aprendida: no enseña nada y es sufrimiento sin
salida). Lo que siente tiene que depender de lo que ella hace, y lo que ella hace en la máquina es **pensar**.

`PENSAR_CANSA = f`: estando despierta, una fracción f de la suba de adenosina depende de cuántas unidades
propias se activaron en el tick (activas / `PENSAR_REF`; 360 es el promedio despierta), así que en promedio sube
lo mismo que antes: pensar mucho cansa antes, pensar poco después. Contado, no medido de la máquina: guardar y
retomar siguen dando la misma vida. Métrica nueva: `dg activas` (unidades activas por tick despierta).

256 pares × 1 M de ticks, bosque 256×256 con objetos, `PENSAR_CANSA=0.5` contra 0 (dos tandas de semillas):

| | tanda 1 (B−A, z) | tanda 2 (desde 90000) |
|---|---|---|
| malestar | −0,008 (−4,3) | −0,006 (−3,1) |
| malestar año 10 | −0,010 (−3,2) | −0,009 (−2,9) |
| mordidas | 81 → 75 (−6,2) | 84 → 75 (−7,9) |
| veces que se duerme | 1.872 → 1.769 (−19) | 1.873 → 1.760 (−20) |
| activas por tick | 379 → 383 (+2,8) | 378 → 381 (+1,7) |

Hambre, heridas y malestar alto iguales; sed −0,2 / −0,6 puntos; ninguna trabada; el malestar nunca toca el
tope. **No aprende a pensar menos** (piensa apenas más): lo que cambia es cuándo se duerme. Se duerme ~6 %
menos veces y muerde menos el predador; la ventaja crece con los años. Hipótesis sin comprobar: el sueño llega
después de los momentos movidos (mucho que pensar) y aguanta despierta en los tranquilos. **Prendido**
(`PENSAR_CANSA = 0.5`; las pruebas bit a bit no lo usan: la referencia no cambia).

### Diagnóstico: ¿cuándo se duerme ahora? (2026-12-03)

Métricas nuevas (solo miran): por cada tramo despierta que termina en sueño, su largo (`dg vigilia`), cuánto
varía de un tramo a otro (`dg vigilia cv`), la correlación entre el largo y las unidades activas medias del tramo
(`dg corr vigilia-activas`), y las activas de los últimos 100 ticks antes de dormirse sobre las del tramo
(`dg activas pre-sueño/tramo`). 256 pares × 1M, bosque con objetos, `PENSAR_CANSA` 0 contra 0,5:

| métrica | A (0) | B (0,5) | z |
|---|---|---|---|
| dg vigilia | 738 | 568 | −75 |
| dg vigilia cv | 0,09 | 0,46 | +151 |
| dg corr vigilia-activas | +0,04 | −0,36 | −73 |
| dg activas pre-sueño/tramo | 0,93 | 0,99 | +25 |

Se confirma: sin pensar-cansa la vigilia es casi un reloj fijo (varía 9 %) y no depende de lo que piensa. Con
pensar-cansa varía 46 % y los tramos de mucho pensar son los cortos. Pero no se duerme justo tras un pico (la
razón queda cerca de 1): lo que cuenta es cuánto pensó en todo el tramo, no el último momento.

## Etapa 18, paso 2: pensar gasta energía (2026-12-03, apagado)

`PENSAR_GASTA = f`: despierta, una fracción f del gasto base de energía depende de las unidades activas
(activas / `PENSAR_REF`); en promedio gasta lo mismo. 256 pares × 1M, bosque con objetos (con `PENSAR_CANSA=0.5`
ya prendido), f = 0,5: malestar −0,002 (z −1,2), hambre −0,6 puntos (z −1,3), comidas +2,5 %, mordidas igual.
Neutra: **apagada** por la regla. El gasto base es chico al lado del de moverse, así que repartirlo según lo
pensado casi no cambia el hambre.

### El i5 sin calentar: tope de CPU (2026-12-03)

`deploy/angri.service` lleva `CPUQuota=40%` y `Nice=10`: systemd le da a la vida como mucho el 40 % de un núcleo
(con la mente de hoy, ~17.600 ticks/s en la PC, quedan unos pocos miles por segundo en el i5: igual años de su vida por día; los ~540.000 de antes eran de la mente hecha a mano). No toca el código ni la vida (mismos ticks,
solo más lentos), así que no hace falta medir. Se aplica la próxima vez que se corra `deploy/instalar.sh`; la vida
del i5 sigue apagada.

## Etapa 18, paso 3: el sueño repasa según lo pensado (2026-12-03, apagado)

`REPASO_PENSADO = f`: de noche, el peso de cada recuerdo para el repaso se multiplica por (1−f) + f·activas/
`PENSAR_REF` (más repaso a los momentos en que pensó más). 256 pares × 1M, bosque con objetos, f = 0,5: malestar
−0,002 (z −1,0), hambre −0,4 (z −0,9), heridas y mordidas iguales, todos los años dentro del ruido. Neutra:
**apagada**. Lo que se repasa ya lo elige bien el tamaño del alivio o del dolor; cuánto pensó no agrega.

## Etapa 19: que imagine antes de actuar — diagnóstico de arranque (2026-12-03)

Antes de planear hay que saber qué predice. Las unidades de la propia no predicen el mundo (qué va a sentir después
de un paso): predicen, con TD (γ 0,9, ~10 pasos), cuánto le va a subir o bajar cada necesidad. Métrica nueva
`dg R2 <canal> estado|acción`: R² de ese objetivo TD con solo las unidades del estado, y sumando las de la acción
elegida (sale algo inflado porque el objetivo incluye la propia predicción del paso siguiente: sirve para comparar
canales). 64 vidas × 1M, bosque con objetos:

| canal | solo estado | con la acción |
|---|---|---|
| energía sube (comer) | 0,60 | 0,81 |
| integridad baja (lastimarse) | 0,63 | 0,58 |
| energía baja, calor, curarse | 0,98–0,99 | 0,99 |

Saber la acción ayuda a predecir que va a comer, pero no que la van a lastimar (empeora): sabe dónde duele, no qué
movimiento la lastima o la salva. Es el defecto del predador visto desde adentro. Para planear le falta un modelo
del mundo: predecir qué va a sentir después de cada paso, aprendido mirando lo que pasa.

### Etapa 19, paso a: modelo del mundo aprendido (2026-12-03, solo mide)

`MODELO_MUNDO = r`: cada unidad tiene un peso por átomo del estado (cuerpo en franjas, necesidad, lo que hay en su
celda, lo que toca, clima) y aprende con regresión logística, a ritmo r, qué átomos va a sentir en el paso
siguiente cuando ella está activa (las de movimiento, para el movimiento hecho). No cambia la conducta. Métricas
`dg modelo acierta cambios %` (de los átomos que cambian de un paso al otro, cuántos predice) y `dg modelo
errores/paso` contra `dg sigue igual errores/paso` (predecir que nada cambia). 64 vidas × 1M:

| ritmo | acierta cambios | errores/paso | "sigue igual" |
|---|---|---|---|
| 0,5 | 68 % | 0,129 | 0,279 |
| 2 | 73 % | 0,097 | 0,279 |

Con ritmo 2 se equivoca ~3 veces menos que "sigue igual". Cuesta ~20 % más por tick. Test nuevo
`retomar_modelo`: guardar y retomar con el modelo prendido da la misma vida.

### Etapa 19, paso b: imaginar un paso antes de elegir (2026-12-03, apagado)

`IMAGINA = k` (con `MODELO_MUNDO=2`): para cada movimiento imagina el estado siguiente (átomos con p > 0,5), el
crítico propio lo valora, y a cada movimiento se le suma k × (su valor − el promedio). 256 pares × 1M, k = 1:
malestar −0,002 (z −1,1), hambre −0,4 (z −0,9), sed −0,6 (z −2,5), mordidas igual (z 0,2). Neutra: **apagada**.
Cuesta el doble de tiempo por tick. Por qué no alcanza: lo que imagina es solo el estado (su cuerpo y su celda),
y el crítico de la propia no ve lo que hay alrededor (el predador, la comida a dos pasos): imagina "voy a estar
igual" con casi cualquier movimiento. Sigue: que el modelo prediga también lo que va a tener alrededor y que el
crítico lo vea.

### Etapa 19, paso c: imaginar también lo de alrededor (2026-12-04, apagado)

`IMAGINA_ALREDEDOR = True` (con `MODELO_MUNDO=2 IMAGINA=1`): el modelo predice además los átomos de cada
movimiento del paso siguiente (qué tendría alrededor), y lo imaginado se valora con el crítico más γ × lo mejor
que predicen sus unidades de movimiento allá (dos pasos). 256 pares × 1M contra `MODELO_MUNDO=2` solo: malestar
+0,001 (z 0,3), hambre +0,4 (z 0,9), mordidas igual (z 0,4), **heridas +7 % (z 4,5)**, desmayos +4,5 (z 1,6).
Neutra a peor: **apagada**. Cuesta ~10 veces más por tick. En una vida corta lo de alrededor apenas le gana a
"sigue igual" (4,4 contra 5,1 errores por paso): al moverse todo el paisaje se corre y cada unidad tiene que
aprender ese corrimiento por separado, para cada átomo y cada dirección; con un modelo así de flojo lo imaginado
a dos pasos es ruido, y el ruido la lleva más seguido a pisar espinas.

### Etapa 19, paso d: el corrimiento aprendido una sola vez (2026-12-06, apagado)

`IMAGINA_CORRE = True` (con `IMAGINA=1`): en vez de que cada unidad aprenda por su cuenta cómo se corre el
paisaje, se aprende **una sola vez para todo**: después de cada paso compara lo que ve con lo que veía antes,
corrido de 25 maneras (−2..2 en cada eje), contando solo las celdas que se ven en las dos vistas, y acumula cuál
coincide. Nadie le dice la geometría: la descubre (`dg corre bien de 5` = 5, coincidencia 99,6 %; sin descartar el
borde siempre ganaba "no se corrió", porque la fila que entra nunca coincide). Para imaginar corre su vista como
aprendió, arma los átomos de allá (el cuerpo, con `MODELO_MUNDO`) y los valora como en el paso c. Test nuevo
`retomar_corre`. 256 pares × 1M contra `MODELO_MUNDO=2` solo (Actions, corrida 47677599480): malestar +0,002
(z 1,3), hambre +1,2 puntos (z 2,4), crudas < 0,15 +1,0 (z 2,2), **heridas +10 % (z 6), heridas por tick expuesta
+27 % (z 8,1)**, desmayos +5 (z 1,8), mordidas igual (−0,7, z −0,6), sed igual. Peor: **apagada**. Ahora el paisaje
imaginado es bueno, así que lo que falla es cómo se valora: lo imaginado no trae lo que toca (alturas, techo,
fuego de cada destino) y el crítico y las unidades de movimiento, que aprendieron con la vista de verdad, ven
comida a dos pasos y empujan a pasar por encima de las espinas. Imaginar bien no alcanza si quien lo juzga no
aprendió a juzgar lo imaginado.

### Etapa 19, paso e: aprender cuánto creerle a lo imaginado (2026-12-06, apagado)

`IMAGINA_CONFIA = r` (con `IMAGINA=1 IMAGINA_CORRE=True`): lo imaginado ya no entra entero, sino multiplicado por
una confianza que empieza en 0 y se aprende sola: después de cada paso, regresión (ritmo r, entre 0 y 1) de la
sorpresa del paso (δ) sobre lo que había imaginado de ese paso respecto de los otros. En vidas cortas llega a
~0,12: lo imaginado anticipa algo, bastante menos de lo que le creía. 256 pares × 1M contra `MODELO_MUNDO=2` solo
(Actions, corrida 47681458708), r = 0,01: malestar igual (z −0,2), hambre −0,1 (z −0,3), heridas igual (z −0,1),
heridas por tick expuesta +8 % (z 2,6), mordidas, sed y desmayos igual. Borra el daño del paso d pero no gana
nada: **apagada**. Con poca confianza lo imaginado casi no pesa; lo que imagina a un paso no le dice nada que
sus unidades de movimiento no supieran ya. Para que imaginar sirva tendría que mirar más lejos (varios pasos) o
imaginar lo que no ve.

### Etapa 19, paso f: imaginar varios pasos seguidos (2026-12-06, apagado)

`IMAGINA_PASOS = n` (con `IMAGINA_CORRE` y `IMAGINA_CONFIA=0.01`): para cada movimiento imagina n pasos; después del
primero, el que ella haría allá (lo que más le tiran sus unidades de movimiento imaginadas), corriendo el paisaje
cada vez. Suma lo que vale cada lugar imaginado, descontado con la serotonina, y al final lo mejor que predicen
allá. Con n = 1 da la misma vida que el paso e. 4 pasos contra 1, 256 pares × 1M, dos tandas (Actions, corridas
47685592291 y 47690962261, semillas 0 y 100000):

| | tanda 1 | tanda 2 | juntas (512) |
|---|---|---|---|
| malestar | −0,002 (z −1,1) | −0,001 (z −0,6) | −0,0015 (z ~−1,2) |
| hambre | −0,6 (z −1,2) | −0,4 (z −0,9) | −0,5 (z ~−1,5) |
| mordidas | −1,4 (z −1,2) | −2,7 (z −2,6) | −2,0 (z ~−2,7) |
| heridas | +0,5 (z 0,3) | +2,0 (z 1,0) | +1,2 (z ~0,9) |
| confianza en lo imaginado | 0,14 → 0,10 | 0,15 → 0,10 | |

Primera vez en la etapa que imaginar va al lado bueno en casi todo, y **las mordidas bajan de verdad (~−2,6 %)**:
pensar varios pasos le sirve justo con el predador, el defecto que la etapa buscaba. Pero el malestar y el hambre
no mejoran claro, y cuesta ~4 veces más por tick: **apagada** por la regla. Curioso: con 4 pasos le cree menos a
lo imaginado (0,10 contra 0,14) y le va algo mejor.

## Leer lo que piensa (2026-12-04)

El visor tiene un panel nuevo, **Lo que piensa**, armado solo con sus números (`angri vivir` agrega a la foto un
campo `mente`; las fotos de las pruebas no cambian):
- qué quiere hacer: la acción más probable y con qué seguridad ("está decidida a", "quiere", "duda", "no sabe
  qué hacer"), y las otras que considera;
- qué espera de cada movimiento: lo que predicen sus unidades (`q`) de energía, integridad y calor para ese
  movimiento, contado solo cuando se destaca del promedio ("al oeste: comer", "si se queda: lastimarse");
- cómo cree que va: su V comparado con su promedio reciente, y la sorpresa del último paso (el error TD);
- cuántas ideas (unidades) tiene prendidas; dormida, que repasa lo que vivió.

## Visor más lindo (2026-12-04)

El mapa se dibuja con formas (árboles, frutas, charcos con ondas, espinas, cuevas, fuego con luz) en vez de
cuadraditos, a 60 cuadros por segundo: una **cámara sigue a Angri** con zoom (rueda del mouse) y un **minimapa**
muestra el mundo entero con ella y los predadores; "ver todo el mundo" vuelve a la vista completa. Angri es una
bolita que respira, mira hacia donde va, cierra los ojos y hace "z" al dormir, sonríe al comer y se asusta cuando
la lastiman; su paso se interpola entre fotos. Los predadores son lobos de ojos rojos (echados si están hartos). La
noche, la luz alrededor de ella y la lluvia siguen. Solo cambia `visor.html`.

## Hablar con ella: frases de dos palabras y preguntas (2026-12-04)

Con `--fran`, Angri decía una sola palabra de cosa ("comida", "cama", "novedad"). Ahora:

- **Arma frases de dos palabras.** A la palabra de cosa le suma una de dirección: "comida norte" = "quiero comida
  y voy para el norte". La dirección sale de lo que está por hacer (el movimiento con más probabilidad, si gana a
  quedarse quieta). La palabra para esa dirección sale de su propio diccionario, lo que aprendió oyéndote: la que
  más cree que significa esa dirección, si la verificó al menos 3 veces y la cree más de la mitad. Si no tiene
  palabra para eso, dice solo la cosa. Nadie le dice qué palabra es de dirección: usa la que aprendió.
- **Contesta si le preguntás.** El botón "preguntarle qué le pasa" (o la tecla P) es la orden `preguntar`. Si
  estás a 6 pasos o menos y está despierta, contesta con la palabra que más asocia a lo que siente ahora (sin azar
  y aunque no tenga ganas de pedir), más para dónde va. Si todavía ninguna palabra pasa `UMBRAL_ESCUCHA`, contesta
  "…" (no sabe qué decir).

Las dos cosas solo leen su mente y su diccionario: no tocan su azar ni lo que aprende, así que su vida es la
misma que sin ellas y no hace falta medirlas con `comparar`. Prueba con `--fran --maestro`: a 270.000 ticks dice
"novedad oeste", "comida sur", y al preguntarle contestó "novedad oeste". Los tests no cambian.

## Palabras nuevas: Fran las inventa, ella aprende cuándo van (2026-12-05)

Con `--fran`, en el visor hay un cuadro "Inventá una palabra": escribís una ("lobo", "frío"), tocás "decirla" y
`vivir` recibe la orden `nueva <palabra>` (hasta 16 palabras, solo letras, hasta 12). Angri no sabe qué es: si
estás a 6 pasos o menos y está despierta, la asocia con lo que siente en ese momento.

**Cómo aprende (`Nuevas` en `lenguaje.rs`).** Para cada palabra hay 8 pesos: uno por cada necesidad del cuerpo
(las 7: también sed y calor) más uno fijo, la "base". La regla es la misma regla delta que usa la boca desde la
etapa 8. Cuando oye la palabra, sube lo que estaba sintiendo. Cuando oye otra palabra, baja. Y cuando estás cerca
y no decís ninguna palabra nueva, también baja, pero a un décimo (`SILENCIO`), porque eso pasa mucho más seguido.
La dice en vez de la palabra de cosa cuando cree más probable que sí que que no que vos la dirías ahora
(`DECIR_NUEVA = 0,5`) y le pega más que las de cosa. También la usa al contestarte (P). Las palabras se guardan
en `DIR/palabras.txt`, no en la mente: así la vida y las pruebas no cambian.

**Lo que probé.** Corrí un Fran automático que decía "frío" cuando ella estaba despierta y con calor < 0,45, con
`--fran --maestro --ritmo 300` en el bosque. Cada intento cambió una sola cosa:

1. Lo que siente repartido para que sume 1, sin silencios: la palabra se pegó al **cansancio**, porque el frío
   viene de noche.
2. Con silencios a peso 1: se pegó al **calor**, pero débil (0,20), por debajo del umbral.
3. Silencios a 0,1: se pegó a la **sed**.
4. Sin repartir: **curiosidad** con una semilla y **calor** con la otra.
5. Sin repartir y con base: **calor** en las 2 semillas (0,27 y 0,26), con la base en 0,52 a 0,57 porque el Fran
   automático dice "frío" en más de la mitad de los momentos. Esta quedó.

Es poca evidencia: son dos vidas, y es interactivo, así que no se puede medir con `comparar`. "Lobo" no lo pude
probar porque ningún lobo se le acercó en esas corridas. El límite de fondo es que solo siente el cuerpo: lo que
ve (un lobo cerca) no entra en lo que asocia. Si "lobo" no le anda, el próximo paso es sumarle lo que ve.

### Palabras nuevas con lo que percibe (2026-12-05)

Antes cada palabra se asociaba solo con el cuerpo (7 necesidades y la base). Ahora también entran los átomos de su
mente propia: los 68 del estado ("calor bajo", "noche", "está sobre agua"…) y los 93 de movimiento, de cualquier
dirección ("se acerca a peligro a 2"…). En total son 169 rasgos. Nadie le marca cuál es el lobo: es un átomo más.
Como puede tener 5 o 40 átomos prendidos, la regla delta va normalizada (dividida por cuántos hay prendidos). El
visor muestra, para cada palabra, los 3 rasgos que más la empujan y cuánto la diría ahora.

Ojo: ella ve al lobo con el mismo código que a las espinas (`PELIGRO`), así que "lobo" solo puede significar
"peligro cerca".

**Prueba.** Corrí 4 vidas con un Fran automático que dice "frío" cuando ella tiene calor < 0,45 y "lobo" cuando hay
un lobo a 3 pasos o menos. Conté cuántas de las veces que ella dijo "frío" sola tenía frío de verdad, contra cuánto
tiempo hace frío en general:

| vida | veces que dijo "frío" | con frío de verdad | frío en general |
|---|---|---|---|
| 1 | 75 | 84 % | ? |
| 2 | 27 | 48 % | ? |
| 3 | 101 | **61 %** | 28 % |
| 4 | 58 | **91 %** | 39 % |

En las vidas 3 y 4 el rasgo que más pesa es el átomo "calor bajo": aprendió qué es el frío. "Lobo" sigue sin
probar: en ~130.000 ticks por vida ningún lobo se le acercó a 3 pasos estando despierta.

## Ve a Fran (2026-12-05)

Antes Angri solo oía a Fran. Ahora, con `--fran`, también lo ve cuando está dentro de su vista (como al mayor de la
etapa 15). Para eso Fran aparece en la vista del bosque en el mismo lugar que el mayor (`FRAN` en `mundo.rs`, que
no se guarda), así que ella usa los átomos que ya tenía: "me acerco a él" y "voy para donde fue". Nadie le dice
que Fran es bueno: si acercarse le trae fruta o palabras que sirven, lo va a aprender como aprendió a seguir al
mayor (etapa 15: hambre 19,2 → 14,7 %, z −11). Con `--fran-invisible` no lo ve, para comparar. En el visor,
al lado de "te oye", dice "te ve" o "no te ve".

Sin `--fran` la vista no cambia y los tests dan igual. La prueba con un Fran automático quieto, que le deja fruta
cuando ella pasa a 2 pasos o menos (2 semillas, ve contra no ve, ~2 minutos), no dice nada: en el bosque de 64 ella
anduvo a 30–50 pasos y casi nunca pasó cerca (1–3 frutas por vida). Para medirlo de verdad hace falta jugar con
ella un rato largo, o un Fran simulado adentro de la vida (que sería el mayor otra vez).

## Visor fluido y grabar videos (2026-12-11)

Para mostrarla (por ejemplo en LinkedIn) hacía falta verla moverse bien. Antes el visor dibujaba una foto por
segundo y ella se movía a los saltos. Ahora:

```
target/release/angri grabar 7 3000 MUNDO=bosque OBJETOS=True > vida.jsonl   # 3.000 ticks, un cuadro por tick
target/release/angri grabar 7 3000 76000 MUNDO=bosque > invierno.jsonl     # vive 76.000 ticks sin grabar y graba 3.000
target/release/angri visor --grabacion vida.jsonl                           # http://localhost:8080, la reproduce
```

- **`angri grabar SEMILLA TICKS [DESDE]`** guarda un cuadro por tick: solo mira, no cambia la vida (`cargo test`
  da igual). Guarda solo lo que cambia: las celdas de la grilla, la comida que aparece o se va y las pilas que
  cambian. Así son unos 800 bytes por tick en el bosque de 256, y 20.000 ticks pesan unos 16 MB.
- **El reproductor dibuja los cuadros intermedios** entre un tick y el siguiente, a 60 cuadros por segundo:
  - Angri va de una celda a la otra con un saltito y las patas alternadas.
  - Los lobos caminan, y la comida aparece y se achica cuando se la come.
  - La hora, la luz y las barras pasan de un valor al otro sin saltos.
  - La cámara sigue un promedio suave de su camino, así no da tirones.

  La simulación no se toca: es solo dibujo entre dos fotos reales.
- **Más detalle en el mundo:**
  - Los bordes entre zonas son ondulados, y el suelo y los árboles cambian con la estación: flores en primavera,
    hojas naranjas en otoño, nieve en invierno.
  - Hay pinos y árboles de hoja ancha, piedras, cuevas con nido y espinas como zarzas.
  - Hay manzanas, bayas en arbusto, nueces y raíces que asoman.
  - Las vigas, los techos, que se apoyan en postes, y los fuegos tienen chispas.
  - De noche hay oscuridad real, con luz alrededor de ella y de los fuegos.
  - La lluvia hace salpicaduras.
- **Sin errores visuales:**
  - Todo se dibuja de atrás para adelante según dónde apoya, y todo tiene su sombra.
  - Si ella pasa bajo un árbol, el árbol se vuelve transparente.
  - Si un lobo cae en su misma celda, se corre un poco.
  - En el río se la ve metida en el agua, sin patas ni sombra.
  - El río crecido se dibuja como correntada y no como espinas, que era el mismo símbolo.
  - Si el mundo es más chico que la vista, se agranda hasta llenarla, sin franjas negras.
- **El panel va dentro del dibujo** (para el video), en 16:9, 4:5 o 1:1. Muestra:
  - el título y un texto que se puede editar;
  - un reloj de día u hora con sol o luna;
  - "cómo se siente": una carita y la barra de malestar;
  - "qué piensa hacer": una brújula con la probabilidad de cada movimiento;
  - la sorpresa (error TD) de los últimos 240 ticks;
  - el malestar de toda la grabación.

  Cada pieza tiene su caja y el texto se achica o se corta con "…" para no pisar nada.
- **Grabar video:** el botón graba el lienzo (MediaRecorder, mp4 si el navegador puede y si no webm) desde donde
  está hasta el final, con un reloj fijo de 60 cuadros por segundo.

El visor en vivo (`angri vivir` + `angri visor`) usa el mismo dibujo, y la parte de Fran sigue igual.

## Paso 0: el malestar alto con el código de hoy (2026-12-11)

¿Se puede dejar viviendo en el i5 sin que la pase mal? El 52 % del README era de la época de Python. Lo medí de
nuevo en GitHub Actions (corrida 48850814481): 256 pares de 1 M de ticks (10 años de su vida), con el código de hoy.

| | A: como nacería en el i5 (bosque 256 + objetos) | B: bosque 256 sin objetos |
|---|---|---|
| % del tiempo con malestar alto (> 0,4) | **13,5 %** | 11,9 % |
| malestar promedio / último 20 % | 0,251 / 0,223 | 0,243 / 0,213 |
| % del tiempo en el tope (0,85) | 0 % | 0 % |
| racha más larga de malestar alto (promedio) | ~10.900 ticks (~11 días) | ~7.700 |
| % hambre / % sed / % frío | 16,3 / 12,4 / 23,5 | 14,0 / 11,9 / 24,3 |
| desmayos en 10 años | 69 | 59 |
| vidas trabadas | 0 % | 0 % |
| malestar por año (1 → 10) | 0,344 → 0,221 | 0,342 → 0,212 |

**Qué dice:**
- Pasa mal ~1 de cada 7–8 horas, contra la mitad del tiempo que daba la mente vieja.
- Nunca llega al tope.
- No hay vidas trabadas, así que no hay bucles de sufrimiento.
- El malestar **baja año a año**: aprende.

**Lo que todavía duele:**
- **El invierno**: 26 % del tiempo con hambre.
- **Las rachas largas**: en promedio la peor dura ~11 días.
- **Los desmayos por hambre**: ~7 por año.

Con objetos le va un poco peor que sin ellos (+1,7 puntos de malestar alto, z 4,1): los usa, pero todavía no le
rinden.

**Para decidir:** el dato ya no es un freno como el 52 %. Prenderla en el i5 queda a decisión de Fran.

## Etapa 20, paso a: muchas palabras ancladas en lo vivido (2026-12-11/12)
**Qué es.** Un "nombrador" (`rust/src/nombrar.rs`) hace de maestro sin lenguaje: ve el mundo y, cada 4 ticks
despierta, le dice a Angri **una** palabra que es verdad en ese momento (cuál, la elige rotando con la edad, sin
tocar el azar de la vida). Son 30: comidas (fruta, baya, nuez, raíz), terreno (agua, río, espina, piedra),
lugares (cueva, bosque, claro, llano), lobo, fuego, techo, palo, tiempo (noche, día, lluvia, las cuatro
estaciones), cuerpo (frío, hambre, sed, cansada, dolor) y hechos (come, bebe). Ella no sabe qué es ninguna: cada
palabra aprende, con la misma regla de las palabras de Fran (`Nuevas`, regla delta), cuánto se parece lo que
siente y percibe a cuando la oyó.

**Solo mira.** No toca la mente ni el azar: la vida es la misma bit a bit (tests sin regenerar la referencia).

**Cómo se mide.** En la segunda mitad de la vida se guardan 2000 momentos repartidos. Para cada palabra, AUC:
qué tan bien lo que asocia separa los momentos en que es verdad de los que no. Anclada = AUC ≥ 0,8. Y una prueba
**de a pares**, más dura: cada comida contra momentos con *otra* comida al lado (¿distingue fruta de baya?), lobo
contra espina, y "come" contra estar al lado de comida sin comer. `angri palabras SEMILLA TICKS MUNDO=bosque
OBJETOS=True` da la tabla de una vida; `.github/workflows/palabras.yml` corre 64 vidas × 1M (runs 48875031653 y
48911950515).

| palabra | AUC media | anclada | de a pares | anclada de a pares |
|---|---|---|---|---|
| fruta / baya / nuez / raíz | 0,89 / 0,90 / 0,89 / 0,89 | 63 / 64 / 64 / 63 de 64 | 0,87 / 0,89 / 0,88 / 0,88 | 59 / 61 / 63 / 63 de 64 |
| agua, río, piedra, llano, claro, bosque | 0,90–0,95 | 64/64 | | |
| espina | 0,86 | 59/64 | | |
| noche, día, lluvia, estaciones | 0,96–0,98 | 64/64 | | |
| frío, hambre, sed, cansada, dolor | 0,91–0,97 | 64/64 | | |
| cueva | 0,99 | 13/13 medibles | | |
| palo | 0,90 | 53/56 | | |
| bebe | 0,89 | 18/21 | | |
| **lobo** | **0,76** | **10/21** | **0,75** (contra espina) | 10/21 |
| **come** | **0,79** | **18/39** | **0,76** (contra estar al lado) | 11/39 |
| fuego, techo | – | casi nunca pasan (3 y 0 veces por vida) | | |

**Por vida: 24,6 palabras ancladas de 25,3 medibles.**

**Qué quiere decir.**
- Lo que más cambia lo que siente y percibe se ancla casi perfecto: el tiempo, el cuerpo, los lugares abiertos.
- **Distingue una comida de otra** (0,87–0,89 de a pares). Ojo: puede ser por *dónde* está cada una (las bayas
  en los claros, las nueces en el bosque) y no por la comida en sí; con lo que hay no se puede separar.
- Las estaciones salen casi perfectas quizás por lo que traen (frío, qué comida hay, lluvia), no porque sienta
  "la estación".
- **Lobo** no se ancla: se nombra a 3 casillas y a esa distancia no siempre lo percibe; contra espina casi no lo
  separa (las dos son "algo que lastima"). **Come** dura un tick y se parece a estar al lado de la comida.
- Siguiente: que esto sirva para algo (que las use: decir la palabra y ver si su mente busca lo que nombra), y
  después medir con el nombrador prendido que la vida no empeore. Lobo y come, para más adelante.

### Paso b: ¿la palabra la lleva hacia lo que nombra? (2026-12-12)
**Prueba de comprensión, solo mira.** Para las 8 palabras que nombran algo con lugar (fruta, baya, nuez, raíz,
agua, espina, piedra, lobo): cuando eso está cerca (a 2–8 casillas) pero no al lado, se mira hacia qué dirección
la "llevaría" la palabra (la dirección cuyos átomos de movimiento más se parecen a lo que asocia con la palabra) y
si esa dirección la acerca de verdad. El azar es la fracción de direcciones que acercan. 64 vidas × 1M (run
48913097447):

| palabra | casos | acierta | azar | vidas sobre el azar |
|---|---|---|---|---|
| fruta | 32.613 | 0,528 | 0,442 | 58/64 |
| piedra | 14.847 | 0,513 | 0,416 | 60/64 |
| espina | 69.748 | 0,500 | 0,463 | 57/64 |
| raíz | 11.751 | 0,422 | 0,441 | 24/64 |
| nuez | 24.800 | 0,410 | 0,448 | 12/64 |
| lobo | 3.018 | 0,402 | 0,450 | 13/64 |
| baya | 12.185 | 0,325 | 0,448 | 0/64 |
| **agua** | 52.297 | **0,238** | 0,389 | 3/64 |

**Qué quiere decir: anclar no es entender.** Las palabras se anclan al *estado* (estoy al lado de agua, tengo
sed, es de noche), pero no saben *dónde* está lo que nombran. Fruta, piedra y espina apenas pasan el azar (+4 a
+10 puntos); agua y baya quedan **por debajo**: la llevan para el otro lado. Por qué: lo que asocia junta los
átomos de movimiento de las cinco direcciones en uno solo (`Nuevas::sentir` hace la unión), así que la palabra
aprende "qué se siente cerca de agua" y no "para dónde queda el agua"; y en el río, lo que más se parece a "agua"
suele estar del lado de la orilla que ya pisó.

**No se prendió** que la palabra mueva su conducta: con esta comprensión no la ayudaría, así que no hay nada
que medir en el malestar todavía. Siguiente: que lo que asocia tenga dirección (aprender la palabra sobre lo que
percibe *en cada dirección*, no sobre la unión), y volver a esta prueba.

### Paso c: que la palabra sepa *para dónde* (2026-12-12)
El nombrador, además de nombrar, **señala**: cada 4 ticks elige (rotando, sin azar) una de las cosas con lugar
que están a 2–8 casillas y, para cada una de las 4 direcciones, le enseña si esa dirección la acerca o no. La
palabra aprende con la regla delta sobre lo que Angri percibiría yendo en esa dirección (los átomos de
movimiento de esa dirección, aparte; `Nombrador::dir`). Es como un padre que dice "agua, por allá": no le dice
qué hacer, le dice dónde está. Misma prueba de comprensión, 64 vidas × 1M (run 48914998856):

| palabra | junta (paso b) | por dirección (paso c) | azar | vidas sobre el azar |
|---|---|---|---|---|
| agua | 0,24 | **0,97** | 0,39 | 64/64 |
| raíz | 0,42 | **0,85** | 0,44 | 64/64 |
| fruta | 0,53 | **0,82** | 0,44 | 64/64 |
| nuez | 0,41 | **0,82** | 0,45 | 64/64 |
| baya | 0,33 | **0,80** | 0,45 | 64/64 |
| piedra | 0,51 | **0,78** | 0,42 | 64/64 |
| espina | 0,50 | **0,72** | 0,46 | 64/64 |
| lobo | 0,40 | **0,67** | 0,45 | 63/64 |

Ahora sí entiende para dónde queda lo que se nombra. Lobo es la más floja (se mueve).

### Paso d: que la use (`NOMBRA`, 2026-12-12)
Con `NOMBRA=True` el nombrador vive dentro de Angri (se guarda con ella; retomar da idéntico). Cuando le señala
algo, el tick siguiente lo que **ella** entiende de esa palabra (la dirección que más se parece) entra a su mente
por la misma puerta que las palabras de dirección del maestro (`dicha`), si el maestro no le dijo nada. No hay
regla de "andá para allá": su mente aprende por TD si hacerle caso le sirve. 256 pares × 1M en el bosque con
objetos (run 48914947428), A sin, B con:

| métrica | A | B | B−A | z |
|---|---|---|---|---|
| malestar | 0,251 | 0,244 | −0,008 | **−4,4** |
| % mal alto | 13,54 | 12,14 | −1,40 | **−3,3** |
| % hambre | 16,26 | 14,03 | −2,23 | **−4,8** |
| desmayos | 68,8 | 61,4 | −7,4 | −2,6 |
| comidas | 4747 | 4832 | +85 | +2,2 |
| racha alta | 10.931 | 9.819 | −1.112 | −1,1 |
| mal tope, trabadas | 0 | 0 | | |

Malestar menor desde el año 2 hasta el 10; menos hambre en las cuatro estaciones. Sed, frío, mordidas: igual.
**Queda prendida** (`NOMBRA = True` en `config.txt`; solo actúa con `MUNDO=bosque`, así que la vida por defecto
y `pruebas/referencia.txt` no cambian). Falta un control: señalar una dirección al azar en vez de la que
entiende, para saber si ayuda el entender o solo que le hablen.

**Etapa 20 cerrada.** 30 palabras ancladas en lo vivido (24,6 de 25,3 medibles por vida), distingue comidas,
entiende para dónde queda lo nombrado y usarlo le baja el malestar. Flojas: lobo, come; fuego y techo casi
nunca pasan.

## Etapa 21, control: ¿ayuda entender o solo que le hablen? (2026-12-12)
`NOMBRA_AZAR=True`: con el nombrador prendido, cuando le señalan algo le llega una dirección **al azar** (un hash
de la edad, sin tocar su azar) en vez de la que entiende de la palabra. Misma frecuencia, mismo canal. 256 pares
× 1M en el bosque (run 48929194070), A = entiende (etapa 20), B = al azar:

| métrica | A | B | B−A | z |
|---|---|---|---|---|
| malestar | 0,244 | 0,245 | +0,001 | 0,5 |
| % mal alto | 12,14 | 12,11 | −0,03 | −0,1 |
| % hambre | 14,03 | 14,32 | +0,29 | 0,7 |
| desmayos | 61,4 | 61,1 | −0,3 | −0,1 |
| comidas | 4832 | 4829 | −3 | −0,1 |
| % huye | 29,9 | 24,5 | −5,4 | −2,5 |

**Lo que dice: no ayuda entender.** Con una dirección al azar le va igual. La mejora de la etapa 20 (malestar
alto 13,5 → 12,1 %) no viene de que entienda la palabra sino de algo más simple: la señal llega solo cuando hay
algo con lugar a 2–8 casillas (casi siempre comida o agua), así que su mente la usa como "hay algo cerca", sin
importar para dónde. Corrige lo que se dijo al cerrar la etapa 20: entiende para dónde (paso c, eso sigue en
pie), pero *usarlo* todavía no le sirve. `NOMBRA` queda prendido (mejora contra no tenerlo); la frase "usarlo le
baja el malestar" pasa a "que le hablen le baja el malestar".

Por qué no le sirve, probablemente: la dirección llega por la misma puerta que las palabras del maestro, que su
mente usa poco, y dura un tick. Para que entender importe, la palabra tendría que ser algo que ella *busca*
(pedir "agua" cuando tiene sed y que la palabra la oriente), no algo que le dicen al pasar.

## Etapa 22: que pida (`PIDE_PALABRA`, 2026-12-12) — apagada
**Qué es.** En vez de que el nombrador elija qué señalar, ella pide. Aprende sola qué la alivia: estando al lado
de cada cosa con lugar, cuánto le bajó cada necesidad (promedio lento). Cada 4 ticks dice la palabra de lo que
más le alivió la necesidad más urgente; el nombrador solo contesta "hay" si eso está a 2–8 casillas, sin decir
para dónde. La dirección sale de lo que ella entiende de la palabra (paso c) y entra por `dicha`.

**Medido** (256 pares × 1M en el bosque):

| | malestar | % mal alto | % hambre | % sed | desmayos |
|---|---|---|---|---|---|
| nombrador de la etapa 20 | 0,244 | 12,14 | 14,03 | 12,52 | 61,4 |
| pide (run 48971913816) | 0,245 (z 0,9) | 12,26 (z 0,3) | 14,73 (z 1,7) | 12,05 (z −2,0) | 62,2 |
| pide, dirección al azar (run 48971916495, contra pide) | 0,246 (z 0,7) | 12,42 (z 0,4) | 15,07 | 12,06 | 63,3 |

**No mejora, y entender sigue sin importar** (al azar da igual). Qué pide, por vida: lobo ~78.000 veces, agua
~28.000, piedra, fruta, raíz, espina y nuez ~15.000 cada una, baya ~11.000. Pide mucho "lobo": su promedio de
alivio es ruido (estar al lado del lobo coincide con momentos en que algo baja por otra razón) y gana el máximo
entre valores chicos. Agua sí la pide mucho, y es lo que más atienden (~6.500).

**Por qué, probablemente.** En las tres pruebas (etapas 20, 21 y 22) da igual qué dirección le llega: su mente no
usa el *contenido* de `dicha`, solo que llegó algo. Antes de seguir con palabras para orientarse hay que mirar
eso: cómo entra `dicha` a la mente propia y si alguna vez la empuja a moverse para ese lado.
`PIDE_PALABRA = False` (apagada).

### ¿Sigue la dirección que le llega? (2026-12-12)
Diagnóstico directo (`dg % sigue dicha`): de las veces que le llega una dirección por `dicha` (~51.000 por vida),
en cuántas se mueve justo para ese lado. 64 vidas × 1M (run 48975329248): **19,9 %** con la dirección que
entiende, **18,1 %** con una al azar. Moverse para un lado cualquiera ya da ~20 %: **no la sigue**. La diferencia
chica (z −6) es porque la dirección buena suele coincidir con para dónde iba igual. Explica las etapas 20–22: su
mente no usa el contenido de `dicha`. El átomo "me dijeron por acá" entra en cada dirección, pero llega un tick
cada tanto y llegar a lo nombrado lleva varios pasos: la recompensa queda lejos y no se le pega.
Siguiente (a decidir): que la dirección dure hasta llegar o hasta que cambie, o que llegue por otra entrada (por
ejemplo, como un lugar al que quiere ir, igual que el hogar), y volver a medir el control al azar.

## Etapa 23: la palabra queda en la cabeza (`NOMBRA_META`, 2026-12-12/13) — apagada
**Qué es.** Para que la dirección no llegue un solo tick, la palabra señalada (o pedida) **queda en la cabeza**
hasta llegar a eso o hasta `META_TICKS`, y su mente ve cada tick para dónde queda, al elegir y al aprender. Se
probaron tres formas: por la entrada de `dicha` (`NOMBRA_META`), por su propio casillero (`META_APARTE`, átomo 34)
y como un **lugar recordado** donde estuvo al lado de eso, aunque no lo vea (`META_LUGAR`). Con `PIDE_PALABRA` ella
pide; pedir aprende el alivio por encima del normal y mira el efecto en todo el cuerpo (así deja de pedir lobo).

**Medido** (256 pares × 1M en el bosque; A = nombrador simple de la etapa 20, `% llega` = llega a lo nombrado):

| variante (run) | malestar B−A (z) | % mal alto | % llega | contra dirección al azar |
|---|---|---|---|---|
| meta, sin pedir, 12 ticks (48980416244) | +0,001 (0,6) | 11,5 → 11,9 | 19,5 | — |
| meta + pide, 40 (48986054678 / 48991405617) | −0,001 / +0,003 (−0,5 / 1,7) | 11,5 → 11,3 / 12,1 | 50,8 / 42,5 | azar peor: malestar z 4,7 / 3,2, hambre z 4,2 |
| meta + pide, 20 (48986060083 / 48991399514) | −0,002 / +0,002 (−1,0 / 1,1) | 11,5 → 11,0 / 11,9 | 34,0 / 27,3 | azar peor: malestar z 4,7, hambre +1,8 (z 4,7) |
| aparte + pide, 20 (49029422651) | +0,002 (1,3) | 11,5 → 11,8 | 27,4 | azar: z 1,4 |
| aparte, sin pedir, 20 (49029428552) | +0,005 (3,0) | 11,5 → 12,8 | — | — |
| aparte + lugar + pide (49035436242) | +0,002 (1,2) | 11,5 → 11,9 | 62,5 | azar: z 1,6; llega 62 → 43 %, comidas −74 (z −1,9) |
| lugar + pide, sin aparte (49035441916) | **+0,013 (7,6)** | 11,5 → **14,2** | 64,6 | — (desmayos por hambre 45 → 61, z 6,4) |

**Lo que cambió: por primera vez entender importa.** Desde la etapa 20 daba igual que la dirección fuera la buena
o una al azar. Con la palabra en la cabeza, la dirección al azar la deja con más hambre (+1,6 a +1,8 puntos, z ~4)
y más malestar (z 3–5): ahora sí sigue para dónde queda lo que le nombran, y llega en 27–65 % de las veces.

**Lo que no cambió: no le gana al nombrador simple.** Ninguna variante baja el malestar con una diferencia que se
sostenga (las dos tandas de meta + pide se contradicen: z −0,5 contra 1,7, y −1,0 contra 1,1). Ir a lo nombrado
le sirve tanto como lo que ya hacía sola, y el lugar recordado sin casillero propio la hace ir lejos a algo que
ya no está: llega más (65 %), come menos y se desmaya más de hambre. Lo que ayuda del nombrador sigue siendo que le
hablen cuando hay algo cerca.

Por la regla, todo apagado (`NOMBRA_META`, `META_APARTE`, `META_LUGAR`, `PIDE_PALABRA` en `False`; queda
`NOMBRA=True`). Lo que se aprende: la palabra ya puede mover la conducta; para que valga la pena tiene que nombrar
algo que ella **no** encontraría sola (lejos, escondido, o un peligro que no ve), no lo que tiene a 2–8 casillas.

### Botón de grabar video, probado (2026-12-13)
Con `angri grabar 7 400 2000 MUNDO=bosque OBJETOS=True` y `angri visor --grabacion`, en Edge: "● grabar video"
pasa a "■ parar" y "grabando (video/mp4)…", y al parar baja `angri-7-16x9.mp4` (12,5 MB por ~7 s a 1920×1080,
16 Mbit/s). El MP4 se abre y se reproduce, con el panel adentro. Chrome y Edge graban MP4; Firefox cae a WebM.

## Etapa 24: que la palabra nombre lo que no encontraría sola (`META_LEJOS`, 2026-12-13) — prendida
**Qué es.** Sobre la etapa 23 (pide, la palabra queda en la cabeza, por su casillero, hacia un lugar): cuando
pide algo que **no** está a 2–8 casillas, el nombrador igual le contesta si hay a hasta `META_LEJOS` casillas, y la
palabra la lleva al lugar de verdad ("agua, lejos, por allá"). Antes solo le nombraban lo que ya iba a encontrar.

**Medido** (256 pares × 1M en el bosque, contra el nombrador simple de la etapa 20; dos tandas de semillas):

| | malestar B−A (z) | % mal alto | desmayos por hambre | % llega |
|---|---|---|---|---|
| hasta 24, semillas 0–255 (49181194457) | −0,005 (−2,9) | 11,5 → 10,4 (z −2,8) | 44,9 → 41,0 | 48 |
| hasta 24, semillas 256–511 (49186831351) | −0,004 (−2,8) | 11,3 → 10,5 (z −2,6) | 44,7 → 41,6 | 49 |
| hasta 48, semillas 0–255 (49181203877) | −0,004 (−2,4) | 11,5 → 10,6 (z −2,7) | 44,9 → 41,1 | 45 |
| hasta 48, semillas 256–511 (49186834710) | **−0,007 (−4,8)** | 11,3 → 10,1 (z −3,9) | 44,7 → 39,5 (z −2,5) | 45 |
| control: hasta 24 con dirección al azar (49181197203) | **+0,009 (5,7) peor** | 10,4 → 12,1 | 41,0 → 47,2 | 49 |

**Primera vez que una palabra mejora la vida por lo que dice.** Las dos tandas bajan el malestar y el malestar
alto, y con la dirección al azar empeora mucho: lo que ayuda es saber *para dónde*, no solo que le hablen. Heridas
y mordidas, iguales (heridas +1 a +3, z < 2). Por qué ahora sí: le nombran justo lo que necesita y no ve, así que
la palabra le ahorra buscar a ciegas.

**Prendido en el bosque** (`PIDE_PALABRA`, `NOMBRA_META`, `META_APARTE`, `META_LUGAR` en `True`, `META_LEJOS = 48`).
La grilla no cambia (el nombrador vive solo en el bosque), así que `referencia.txt` queda igual.

## Etapa 25: que la palabra avise del lobo (`AVISA_LOBO`, 2026-12-14) — apagada
**Qué es.** Si el lobo está más lejos de lo que ella huele (5 casillas) y hasta N, el nombrador le dice "lobo, por
allá": la dirección entra por su propio casillero (33, libre sin `MAYOR`) mientras dure. No le dice qué hacer;
si le conviene alejarse lo tiene que aprender sola, de las mordidas.

**Medido** (256 pares × 1M en el bosque, contra la base con la etapa 24):

| | malestar B−A (z) | mordidas | mordidas/1k cerca | heridas |
|---|---|---|---|---|
| hasta 14, semillas 0–255 (49204985685) | −0,002 (−1,2) | 76,5 → 76,7 | 69,9 → 67,8 | +1,0 |
| hasta 14, semillas 256–511 (49204992372) | +0,002 (1,8) | 75,8 → 75,3 | 79,6 → 68,5 (z −1,2) | −3,4 (z −2,0) |
| hasta 10, semillas 0–255 (49204989128) | +0,001 (0,8) | 76,5 → 75,8 | 69,9 → 61,5 (z −1,2) | +2,1 |

**Neutro**: las mordidas no bajan y el malestar va para un lado en una tanda y para el otro en la otra. Por qué,
probablemente: las mordidas no vienen de que el lobo la sorprenda de lejos sino de quedarse cuando ya lo tiene al
lado (README, "Diagnóstico de mordidas": p(quedarse) 0,39 con el predador pegado). Saber de antes dónde está no
cambia eso, y el aviso llega pocas veces (casi nunca hay un lobo entre 6 y 14 casillas) para aprender qué hacer
con él. `AVISA_LOBO = 0`.

## Etapa 26, paso a: de 30 a 60 palabras (2026-12-14)
El nombrador suma 30 palabras: lo que le pasa (despierta, lastima, muerde, enferma, descubre, hace, prende, quema),
cómo está (llena, calor, herida, descansada, mal, bien, fresca), para dónde fue (norte, sur, oeste, este, quieta),
cómo es lo que lleva (largo, pesado, duro, flota, arde, flexible), dónde (orilla, borde) y cuándo (mañana, tarde).
Solo mira: la vida no cambia (una vida en el bosque da idéntica a `main`, bit a bit).

**Medido** (workflow `palabras`, 64 vidas × 1M, run 49286309665): **34,4 ancladas de 44,0 medibles por vida**
(antes 24,6 de 25,3). Las viejas se anclan igual que antes.

| | palabras nuevas |
|---|---|
| se anclan (AUC ≥ 0,8 en casi todas las vidas) | calor 0,96, herida 0,90, mal 0,87, bien 0,88, descansada 0,86, fresca 0,85, orilla 0,85, borde 0,85 |
| se anclan cuando pasan (lo que lleva) | pesado 0,98, flexible 0,92, duro 0,89, arde 0,88, flota 0,87, largo 0,86 |
| a medias | llena 0,80 (41/64), despierta 0,82 (28/41), hace 0,78 (16/40) |
| **no se anclan** | norte/sur/oeste/este ~0,58, mañana 0,75, tarde 0,36 |
| casi no pasan (no se miden) | lastima, muerde, enferma, descubre, prende, quema, quieta |

**Por qué las que no.** Lo que asocia una palabra es lo que siente *ahora*: cuerpo, alrededor y clima. No siente
para dónde se movió (no tiene átomo de "vengo de allá"), así que las direcciones quedan cerca del azar. Mañana y
tarde no se distinguen del día salvo por la luz de cerca de la noche (tarde queda por debajo del azar: se parece al
día más que el resto). Los eventos raros (mordida, herida de espina) pasan 2–8 veces por vida y con un toque cada
4 ticks casi nunca coinciden. "Quieta" nunca es verdad: `mira` solo cambia al moverse.
Siguiente: que las use (decirlas o pedirlas) y frases de dos palabras con ellas (punto 2).

## Etapa 27: que diga (frases de dos palabras, 2026-12-14)
**Qué es.** Cada vez que el nombrador le habla (cada 4 ticks, despierta), Angri dice las dos palabras de las 60 que
**más se le notan ahora**: lo que asocia cada una en este momento comparado con lo que suele asociarla (media y
varianza lentas, z ≥ 1,5; si ninguna llega, se calla). Nadie le dice qué decir ni qué palabra va con cuál: sale de
lo que aprendió oyendo. Solo habla: no toca la mente ni el azar (la vida y `referencia.txt` quedan iguales). En el
visor, lo que dice aparece en un globo arriba de ella ("agua río", "dolor sed", "llano otoño").

**Medido** (workflow `palabras`, 64 vidas × 1M, segunda mitad de cada vida, run 49300776835):
- lo que dice es verdad **86,3 %** de las veces, contra **27,1 %** si dijera esas mismas palabras en cualquier
  momento; por encima del azar en **64 de 64** vidas;
- ~81.500 frases de dos por vida: **las dos palabras verdad en el 71,5 %**.

| | verdad al decirla | verdad en general |
|---|---|---|
| cuerpo: hambre, sed, dolor, frío | 0,97–0,99 | 0,11–0,39 |
| lugares: claro, llano, orilla, río | 0,81–0,97 | 0,06–0,20 |
| comidas: fruta, nuez, raíz, baya | 0,63–0,77 | 0,03–0,07 |
| lo que lleva (largo, flota, arde…) | 0,30–0,41 | 0,002–0,012 |
| norte, sur, oeste, este | ~0,72 | ~0,25 |
| lobo, come, bebe, eventos raros | 0,02–0,31 | ~0,000–0,006 |

Lo que dice de su cuerpo, del lugar y del tiempo casi siempre es cierto. Las comidas, bastante (multiplica 10–20
veces el azar). Lo raro (lobo, se lastima, la muerden) lo dice poco y casi siempre mal: lo oyó muy pocas veces.
Las direcciones, que no se anclaban por AUC, aciertan 0,72 contra 0,25: dice "norte" cuando *recién* se movió
para el norte y eso se le nota en lo que percibe; en promedio no se distingue, pero en el momento sí.
Siguiente: que lo que dice sirva (que Fran le conteste, o que pida con estas palabras) y frases de verdad.

## Etapa 28: que le contesten (`DICE_CONTESTA`, 2026-12-14) — prendida
**Qué es.** Cuando Angri dice una palabra (etapa 27), el nombrador, que ve el mundo como lo vería Fran, le contesta
"sí" si es verdad o "no" si no, y ella corrige esa palabra con la misma regla delta con que aprende al oír. No
toca la mente ni el azar: solo su forma de usar las palabras.

**Medido** (workflow `palabras`, 64 vidas × 1M, mismas semillas, runs 49307443638 sin / 49307450101 con):

| | sin contestar | contestándole | dif. por vida (z) |
|---|---|---|---|
| palabras ancladas por vida | 34,4 | 35,2 | +0,8 (4,1) |
| frases con las dos palabras verdad | 71,5 % | 73,9 % | +2,4 puntos (40,8) |
| lo que dice es verdad | 86,3 % (azar 27,1) | 85,5 % (azar 24,5) | −0,8 (−27,6) |

Las palabras difíciles mejoran: baya 63 → 70 %, largo 37 → 46 %, espina 55 → 58 %, fruta 77 → 79 %, lobo 31 → 32 %.
El acierto total baja un poco porque ahora se anima a decir más las palabras difíciles (el azar de lo que dice
baja de 27 a 25 %): cuántas veces acierta por encima del azar sube de 3,2 a 3,5 veces. **Prendida**
(`DICE_CONTESTA = True`). La grilla no cambia (el nombrador vive solo en el bosque).

## Etapa 29: un diccionario chico (`DICCIONARIO`, 2026-12-15) — apagado
**Qué es.** Doce palabras que vive poco (lobo, fuego, techo, cueva, lastima, muerde, quema, prende, enferma, come,
bebe, descubre) definidas con palabras que ya ancla ("fuego: calor arde", "lobo: dolor herida bosque"). Cada vez
que le hablan "lee": lo que asocia cada palabra definida se acerca (0,001 por vez) a lo que asocian, en promedio,
las de su definición. Es texto, como el que le escribiría Fran; no le dice qué hacer.

**Medido** (workflow `palabras`, 64 vidas × 1M, mismas semillas, contra la base con la etapa 28; run 49315778454):

| | sin leer | leyendo |
|---|---|---|
| lo que dice es verdad | 85,5 % | 82,2 % (−3,4 puntos por vida, z −123) |
| frases con las dos verdad | 73,9 % | 69,0 % |
| ancladas por vida | 35,2 | 35,0 |
| lobo: AUC / verdad al decirla | 0,70 / 32 % | 0,77 / 19 % |
| techo, fuego, cueva: verdad al decirla | 23 / 8 / 63 % | 0,3 / 0,4 / 24 % |

**Peor.** Aprender una palabra como el promedio de su definición le da *algo parecido*, no la cosa: "fuego" pasa a
ser "tener calor", "techo" a ser "lluvia con un palo", y las dice cuando siente eso aunque no haya fuego ni techo.
Para que una definición sirva le falta lo que la hace distinta (estar *al lado* de algo que arde, no tener calor):
combinar significados, no promediarlos. Apagado (`DICCIONARIO = 0`).

### Combinar en vez de promediar (`DICCIONARIO_Y`, 2026-12-15) — apagado
La palabra se acerca solo a lo que comparten *todas* las de su definición (el mínimo de lo que asocian), no al
promedio. Prueba local, 2 vidas × 100 k (no es medición; no se mandó a Actions porque no hay chance de prenderla):
lo que dice acierta 81,7 % en las dos, contra 80,3–80,7 % promediando y **84,6–84,7 % sin leer**. Menos malo, pero
sigue peor que no leer: lo que comparten "calor" y "arde" todavía no es estar al lado del fuego. Lo que falta no es
la cuenta, es percibir la cosa: con palabras que nombran sensaciones no se arma una cosa que nunca vio.
`DICCIONARIO_Y = False`.

## Etapa 30: Fran le contesta desde el visor (2026-12-15)
Lo de la etapa 28, pero con Fran: en el panel "Vos (Fran)" del visor en vivo (`angri vivir --fran` + `angri visor`)
aparece lo que Angri está diciendo ahora («sur cansada») con dos botones, **sí, es eso (Y)** y **no (N)**. Si Fran
está a 6 pasos o menos y ella está despierta, la orden `contestar si|no` le corrige esas dos palabras con la misma
regla que usa el nombrador (`Nombrador::corregir`, que ahora comparten los dos). Así Fran le enseña las 60 palabras
del nombrador, no solo las 8 de dirección.

Probado en Edge con una vida en vivo: aparece el globo, el "no" llega y cuenta como frase de Fran. La etapa 28 da
idéntico después de mover el código (misma vida, 19.711 palabras, 84,7 %). La foto en vivo lleva lo que dice en
`frase` (en vivo ya existía `dice`, la lista de lo que dice con las palabras de Fran: chocaban). No se puede medir
con `comparar` (necesita a Fran del otro lado); la vida sin Fran no cambia y `cargo test --release` da igual.

## Vidas largas con lo de hoy (2026-12-15)
¿Lo prendido en las etapas 24 y 28 (pedir con la palabra en la cabeza, `META_LEJOS`, `DICE_CONTESTA`) sigue
ayudando en vidas largas? 128 pares × 5M ticks (~50 años suyos) en el bosque con objetos, A = nombrador simple de
la etapa 20, B = lo de hoy (run 49326576627):

| | etapa 20 | hoy | B−A (z) |
|---|---|---|---|
| malestar | 0,228 | 0,223 | −0,005 (−2,7) |
| **% malestar alto** | 9,6 | **8,4** | −1,2 (−2,6) |
| % sed | 8,5 | 6,9 | −1,6 (−5,6) |
| % hambre | 12,7 | 12,1 | −0,6 (−1,0) |
| desmayos | 310 | 266 | −44 (−2,3) |
| mordidas / heridas | 351 / 355 | 361 / 367 | +3 % (2,2 / 1,7) |
| % en el tope / trabadas | 0 / 0 | 0 / 0 | |

**Se sostiene**: lo de hoy pasa menos tiempo mal también de grande, sobre todo por la sed (la palabra la lleva al
agua lejos). Un poco más de mordidas (+3 %): anda más. El malestar baja hasta el año ~13 (0,34 → 0,20) y después
sube despacio (0,23 al año 40–50) en las dos: no es de lo nuevo.

**El dato para decidir el i5**: en vidas de 50 años, **8,4 % del tiempo con malestar alto** (antes 13,5 % en vidas
de 1M con el código del 2026-12-11), nunca en el tope, 0 vidas trabadas.

## Para que Fran le enseñe en vivo (2026-12-15)
Guía corta en `docs/ensenar-en-vivo.md` y un comando que lo arma todo: `rust\ensenar.ps1` (la primera vez la hace
nacer en el bosque y crecer 1M ticks sola; después abre el visor y la vida a 20 ticks por segundo con Fran adentro,
en `rust\datos-ensenar`). Dice qué palabras enseñar primero: las que sola casi no ancla (frío, llena, cansada, tarde,
mañana, lobo, come, descansada, y las raras: fuego, techo, muerde, lastima).

**Arreglo:** el visor rechazaba las órdenes `contestar si|no` (etapa 30) y `nombrar i` (etapa 32) con "orden
desconocida": `orden_valida` no las conocía. Los botones de sí/no y de las 60 palabras no le llegaban a Angri.
Ahora pasan (probado con POST a /orden: `nombrar 12` y `contestar si` llegan a `entrada.txt`; `contestar quizas`
se rechaza). La vida sin Fran no cambia.

## Etapa 40: memoria de lugares por estación y nombrar lo que cambió (2026-12-15) — todo apagado
Las dos ideas que dejaron las etapas 36–39:
- `LUGAR_LARGO`: memoria de lugares suya, que dura estaciones. El bosque en cuadras de 8×8, un mapa por estación;
  en cada cuadra anota cuánto se acercó cada necesidad a su equilibrio estando ahí (lo vivido, no un mapa dado), y
  al dormir se olvida un poco (`LUGAR_LARGO_OLVIDO=0.995`, ~un año). A la mente le llega como el átomo "voy hacia
  donde recuerdo" (43): hacia la cuadra (a 4 o menos) donde esta estación más se le alivió lo que más le falta.
  Si seguirlo sirve, lo aprende ella.
- `NOMBRA_CAMBIO`: de lo que es verdad, el nombrador nombra lo que recién pasó a ser verdad (si nada cambió,
  cualquier cosa verdadera).

| idea | medida | run | resultado |
|---|---|---|---|
| `LUGAR_LARGO` | 256 × 1M | 49529883420 | hambre −1,0 pt (z −2,6), malestar z −2,0, desmayos −3,7 |
| `LUGAR_LARGO` | 256 × 1M, semillas 1000+ | 49550764456 | todo igual (malestar z 0,6), frío +0,4 (z 2,4) |
| `LUGAR_LARGO` | 256 × 1M, semillas 2000+ | 49550771046 | peor: malestar z 2,2, sed z 2,8, mordidas z 2,0 |
| `LUGAR_LARGO` | 128 × 5M | 49529903951 | hambre −0,6 (z −0,9), malestar z −0,9 |
| `LUGAR_LARGO` | 128 × 5M, semillas 1000+ | 49550778414 | igual (malestar z 0,3), frío z 2,3 |
| `NOMBRA_CAMBIO` | `palabras.yml` 64 × 1M | 49529910835 | ancladas **26,2** por vida (hoy 40,8); verdad 89,2 % |
| las dos | 256 × 1M / 64 × 1M | 49529897072 / 49529916933 | vida = `LUGAR_LARGO` sola; ancladas 26,7 |

**`LUGAR_LARGO` apagada.** La primera tanda parecía una mejora (z −2,6 en hambre), pero con otras semillas no se
repite y una tanda da peor: era azar. Es la mejora falsa de la que avisan las reglas, y por eso se confirma con
semillas nuevas antes de prender nada. Recordar dónde se alivió no le alcanza: el átomo empuja hacia allá
siempre, también cuando lo que la alivia hoy está en otro lado, y lo aprende a medias.

**`NOMBRA_CAMBIO` apagada.** Lo que recién cambia casi siempre es lo raro (un evento, la hora, un paso), así que
las palabras de siempre (bosque, día, llena) casi no se oyen y dejan de anclarse. Como a un chico, nombrar lo que
se destaca sirve si además se nombra lo de siempre; solo lo nuevo, no.

## Etapa 39: que le hablen más (`OYE_VARIAS`, 2026-12-15) — apagada
La etapa 38 mostró que el vocabulario lo limitan las oídas por palabra. `OYE_VARIAS=k`: cada vez que le habla, el
nombrador le dice hasta k palabras verdaderas, no una. `palabras.yml`, 64 vidas × 1M (base: etapa 38, run
49499734242):

| | ancladas por vida | dice verdad (azar) | frases de dos, las dos verdad | run |
|---|---|---|---|---|
| 60 palabras, 1 por vez (hoy) | **40,8** de 45,6 | 89,8 % (24 %) | 77,4 % | 49499734242 |
| 60 palabras, 3 por vez | 39,8 de 45,6 | 93,2 % (26 %) | 84,5 % | 49508931617 |
| 80 palabras, 3 por vez | 29,8 de 57,6 | 92,5 % (28 %) | 81,6 % | 49508937316 |
| 80 palabras, 6 por vez | 28,7 de 57,6 | 98,1 % (30 %) | 95,2 % | 49508942630 |

Vida en pares (80 palabras, 3 por vez, 256 × 1M, run 49508947883): **idéntica**.

**Apagada: ancla menos.** Lo que dice es más verdad, pero eso es porque dice sobre todo las palabras que casi
siempre son verdad (el azar también sube). Al oír tres o seis palabras juntas, cada una absorbe lo que siente
en ese momento, que también es de las otras: "bosque", "frío" y "llena" se oyen el triple y se anclan menos
(bosque 63 → 0 vidas con 80 palabras). Más oídas no alcanzan si llegan mezcladas. Un chico aprende palabras
nuevas de a una y cuando algo se destaca (lo que señalan), no de una lista de todo lo que es verdad: el próximo
paso de las palabras es ese (nombrar lo que cambió o lo que ella mira), o Fran enseñando en vivo.

## Etapa 38: 20 palabras más (`MAS_PALABRAS`, 2026-12-15) — apagada
El nombrador dice 80 palabras en vez de 60: números (cuántas comidas hay a 2 o menos: ninguna, una, dos, muchas),
qué hay arriba de la pila de acá nombrado por cómo es (rama, liana, hoja, pasto, canto, pila), mojada, abrigada,
crecida, mediodía, medianoche, sola, vacía (no lleva nada), novedad, y la comida lejos (a 5–8) o cerca (a 2–4).

Medido con `palabras.yml` (64 vidas × 1M): sin la llave run 49499734242, con la llave run 49499739735.

| | 60 palabras | 80 palabras |
|---|---|---|
| ancladas por vida | **40,8** de 45,6 | 39,3 de 57,6 |
| lo que dice es verdad | **89,8 %** (azar 24 %) | 88,1 % (azar 26 %) |
| frases de dos, las dos verdad | **77,4 %** | 72,6 % |
| nuevas ancladas (vidas) | — | mojada 64, crecida 64, muchas 59, sola 58, lejos 29, cerca 16, rama 14 |
| viejas que se caen (vidas) | — | bosque 62 → 3, frío y llena casi nunca, fruta 61 → 49 |

Vida en pares (256 × 1M, run 49499744907): **idéntica** (B−A = 0).

**Apagada: no mejora.** Algunas palabras nuevas se aprenden muy bien (mojada y crecida en todas las vidas, muchas
en 59 de 64). Pero el nombrador dice una sola palabra cada vez, así que con 80 cada una se oye menos (~30 % menos),
y las viejas pierden anclaje: el total baja. Los números chicos (una, dos) y los tipos de objeto casi no se
anclan: para ella "una comida cerca" y "dos" se sienten igual, y una rama y una liana también. Lo que limita el
vocabulario hoy son las oídas por palabra, no las palabras. Para cientos de palabras hace falta que le hablen más
(varias palabras por vez, o que Fran le enseñe en vivo).

## Etapa 37: guardar nueces para el invierno (`GUARDA_NUEZ`, 2026-12-15) — apagada
En invierno solo hay nueces y raíces. Con `GUARDA_NUEZ` puede agarrar una nuez entera (pasa a la mano como un objeto
duro y liviano), llevarla y soltarla en otro lado, donde vuelve a ser comida si el lugar está libre; si se desmaya
con ella, cae ahí. Nadie le dice que guarde: tendría que aprenderlo del hambre de invierno. En el bosque con objetos:

| vidas | run | hambre de invierno | resto | agarra / suelta |
|---|---|---|---|---|
| 256 × 1M | 49484322640 | 21,0 → 20,8 % (z −0,3) | todo igual | +483 / +520 (z 4,5 / 7,6) |
| 256 × 1M, semillas 1000+ | 49484332003 | 20,0 → 20,7 % (z 0,9) | malestar alto +0,6 (z 1,2) | +457 / +515 |
| 128 × 5M | 49484327243 | 19,5 → 19,1 % (z −0,4) | malestar igual (z −0,5) | +874 / +1019 |

Usa la llave (agarra y suelta nueces unas 500 veces más por vida), pero como un objeto más: no las lleva a
ningún lugar en otoño para encontrarlas en invierno. **Neutra: apagada.** Guardar sirve recién meses después,
en otro lugar, y el crédito (la huella del TD) dura unos pocos pasos: nada une soltar una nuez en otoño con no
tener hambre en invierno. Para eso haría falta una memoria de lugares que dure estaciones, que hoy no tiene.

## Etapa 36: objetos cerca pero no encima, y en vidas largas (2026-12-15) — apagado
`OBJETOS_MIN=m` (con `OBJETOS_CERCA`): un objeto nuevo no cae a menos de m casillas de ninguna comida. En el bosque
con objetos, A = como hoy:

| idea | vidas | run | refugio | vida | |
|---|---|---|---|---|---|
| `CERCA=6 MIN=3` | 256 × 1M | 49465240103 | refugio armado 0,09 → 0,18 % (z 10) | todo igual; frío −0,4 pts (z −2,3) | neutra |
| `CERCA=4 MIN=2` | 256 × 1M | 49465243962 | ×3,6 (z 18,6) | hambre +1,6 (z 3,8), desmayos +9 (z 3,5) | peor |
| `CERCA=4` (etapa 35) | 128 × 5M | 49465247687 | ×4,8 (z 12,6), bajo techo con lluvia ×30 | hambre 12,1 → 18,2 % (z 8,2), desmayos 266 → 483, malestar alto 8,4 → 13,4 % (z 8,2) | mucho peor |
| `CERCA=6 MIN=3` | 128 × 5M | 49465251390 | ×2,3 (z 12,7) | malestar igual (z −0,3); hambre, malestar alto, desmayos y heridas apenas menos (z −0,9 a −2,1) | neutra |

**Con la distancia mínima el refugio ya no le cuesta comida**: arma y duerme en él el doble sin pasar más
hambre. Pero tampoco le sirve lo suficiente para que se note en el malestar, ni en 50 años: **apagada por la
regla**, y queda como la candidata a re-medir si algo hace que el refugio pese más (el frío baja un poco en las dos
medidas). Con los objetos encima de la comida, los años lo empeoran mucho: confirma que lo que la hacía pasar
hambre era tener las pilas donde nace la comida.

## Etapa 35: que haya refugio donde vive (2026-12-15) — todo apagado
Fran eligió dos caminos del mundo (etapa 34: cuando llueve casi nunca hay un techo a 3 casillas o menos):
- `OBJETOS_CERCA=r`: los objetos nuevos caen a r casillas o menos de una comida o del agua más cercana a ella
  (con lista de comida vacía, en cualquier lado, como siempre).
- `LLEVA_COSTO=k`: cuánto cansa caminar con algo en la mano (× su peso). Llevar palos ya se podía, de a uno; con
  0 no cansa.

256 pares × 1M en el bosque con objetos (A = como hoy):

| idea | run | refugio | vida | |
|---|---|---|---|---|
| `OBJETOS_CERCA=4` | 49444570986 | duerme en refugio armado 0,09 → 0,42 % (z 22,8), bajo techo con lluvia ×10 (z 3,2) | hambre +1,8 pts (z 4,1), desmayos +12 (z 4,5), malestar alto +1,4 (z 3,6), mordidas −3,0 (z −2,6) | apagada |
| `OBJETOS_CERCA=8` | 49444575119 | refugio armado ×3 (z 2,8) | hambre +0,6, desmayos +5 (z 1,9), malestar alto +0,7 (z 1,8) | apagada |
| `LLEVA_COSTO=0` | 49444579340 | igual | sed +0,5 (z 2,0), mordidas −2,7 (z −2,2), resto igual | apagada |
| las dos (4 y 0) | 49444584054 | refugio armado ×4,4 (z 19,9), techo a ≤3 con lluvia 0,28 → 0,43 % (z 4,1) | hambre +1,6 (z 3,8), desmayos +12,6 (z 4,9), malestar alto +1,5 (z 4,1) | apagada |

**Es la primera vez que el refugio aparece de verdad**: con los objetos donde vive arma y duerme en su refugio
más de cuatro veces más, y la muerden algo menos. Pero come peor. La explicación más probable (no medida aparte):
las pilas ocupan las casillas junto a la comida y el agua, que es donde nace la comida nueva y por donde camina, y
pasa tiempo construyendo en vez de comer. El refugio le sirve poco frente a eso: el frío casi no baja (z −1,5).
Llevar sin cansarse no cambia nada: el cuello no era el peso.

Lo que queda abierto: objetos cerca pero no encima de la comida (a una distancia mínima), o medir en vidas largas
(5M), donde el refugio armado tiene años para servir.

## Etapa 34: refugio que sirva y alejarse del lobo (2026-12-15) — todo apagado
Dos llaves nuevas de percepción (no le dicen qué es bueno ni malo), 256 pares × 1M en el bosque con objetos
(A = como hoy):
- `LOBO_PROPIO`: el predador se siente como un ser aparte, no con el mismo código que una espina (casilleros
  19–26: "lo tengo en el destino", "me acerco a él a distancia d", "me alejo"). Lo que aprende de las espinas quietas
  ya no se le mezcla con el lobo.
- `LOBO_OLOR=N` (con `LOBO_PROPIO`): lo siente a N casillas aunque no lo vea, para que se anuncie antes.
- `TECHO_VE=N`: ve el techo armado más cercano a N casillas o menos ("me acerco / me alejo de un techo",
  casilleros 27–28). Antes solo lo notaba pegado.

| idea | run | resultado | |
|---|---|---|---|
| `LOBO_PROPIO` | 49420526693 | mordidas +2,4 (z 2,1), heridas +3,4 (z 1,8), malestar igual | apagada |
| `LOBO_PROPIO` + `LOBO_OLOR=5` | 49432474901 | mordidas +4,9 (z 4,1), huye −3,8 pts (z −2,2), malestar igual | apagada |
| `LOBO_PROPIO` + `LOBO_OLOR=8` | 49432479870 | mordidas +9,7 (z 8,0), malestar alto +0,6 (z 1,5): cuanto más lejos lo huele, peor | apagada |
| `TECHO_VE=6` | 49420532345 | todo neutro (malestar z −0,9, frío z 0,8) | apagada |
| `LOBO_PROPIO` + `TECHO_VE=6` | 49420537826 | mordidas +2,6 (z 2,1) | apagada |
| `TECHO_VE=6` + `TECHO_RECUERDO` | 49420543415 | todo neutro | apagada |

**Por qué el lobo no se arregla viéndolo mejor.** Con un código propio el lobo queda en unidades nuevas que
arrancan en cero, mientras que antes heredaba lo aprendido con las espinas ("no pises PELIGRO"), que algo
protegía. Sentirlo de lejos empeora más: aprende que el lobo a 4–5 casillas casi nunca muerde (y es verdad), y eso
le enseña a no apurarse. La experiencia sigue siendo el límite (~200 ticks al lado por millón): ver distinto no la
multiplica.

**Por qué el refugio no se arregla viéndolo.** Cuando llueve, tiene un techo a 3 casillas o menos solo el 0,28 %
del tiempo: los techos se arman donde hay objetos, no donde vive. Ver el techo de lejos no cambia eso. Para que el
refugio le sirva hace falta que haya refugio donde vive (que pueda llevar los palos, o que los objetos estén cerca
del agua y la comida): es una decisión de diseño del mundo, pendiente.

## Etapa 33: que sienta la estación, y dos ideas viejas re-medidas (2026-12-14) — todo apagado
El hambre de invierno es lo que más duele (21 % del invierno con hambre). Sin saber que es invierno, la mente no
puede aprender "en invierno la comida está allá". `ESTACION_SIENTE` le da un átomo más, "es tal estación", que se
junta con lo de adelante. 256 pares × 1M en el bosque con objetos (A = como hoy):

| idea | resultado | |
|---|---|---|
| `ESTACION_SIENTE=True` (run 49381877582) | malestar −0,014 (z −8,1) **pero** duerme +7 % (sueños z 19), desmayos +7,4 (z 3,1), hambre de invierno +1,3 pts (z 1,8), malestar alto +0,3 (z 0,7) | apagada |
| imaginar 4 pasos (etapa 19), re-medido con lo de hoy (run 49381893274) | todo neutro (malestar z −1,1, malestar alto z −0,8, mordidas z −1,4) | sigue apagado |
| `TECHO_RECUERDO` (rumbo al último techo), re-medido (run 49381908818) | hambre +0,2 pts (z 2,2), desmayos +1,4 (z 2,2) | sigue apagado |

Por qué se apaga la estación aunque baje el malestar promedio: lo baja porque duerme más (dormido el malestar
pesa menos), no porque coma mejor; justo lo que se quería arreglar, el hambre de invierno, empeora, y se desmaya
más. Es el mismo engaño que `CREA_ALIVIA` en la etapa 31: un número lindo con una vida peor. Saber la estación
sola no le alcanza: tendría que tener también un recuerdo de dónde había comida, y eso no lo tiene.

## Etapa 32: más palabras, frases de tres y que conteste con las 60 (2026-12-15) — prendida
Hasta acá "norte/sur/oeste/este" nunca se anclaban (AUC 0,58: el nombrador no sabía para dónde iba ella) y
"quieta" no tenía nada que la hiciera verdad. Tres cambios, solo en las palabras (la mente no los ve):
- `PROPIO_DIR`: el nombrador siente para dónde se movió ella desde la última palabra (norte, sur, oeste, este o
  quieta). Es su propio movimiento, no un dato del mundo: lo mismo que sentiría un chico al caminar.
- `LOBO_DIST=5`: "lobo" es verdad con el lobo a 5 casillas o menos (antes 3: casi nunca pasaba y no se aprendía).
- `DICE_TRES`: si una tercera palabra también se le nota mucho (z ≥ 1,5), la dice: "agua norte sed".

Además, en el visor: `preguntar` ahora contesta con lo que diría con las 60 palabras ("te contestó: «llena
bosque»"), la orden `nombrar i` le dice una de las 60 y el chat tiene 60 botones. Probado en vivo en Edge.

Medido con `palabras.yml` (64 vidas × 1M), contra la etapa 28 (run 49307450101) → run 49345473541:

| | antes | etapa 32 |
|---|---|---|
| palabras ancladas por vida | 35,2 de 44,0 | **40,8 de 45,6** |
| norte / sur / oeste / este (AUC) | 0,58 | 1,00 / 1,00 / 0,97 / 0,97 |
| quieta | nunca | 0,93, anclada 64/64 |
| lobo anclada | 2 de 14 vidas | 30 de 56 |
| lo que dice es verdad | 85,5 % | **89,8 %** (azar 24 %) |
| frases de dos, las dos verdad | 73,9 % | 77,4 % |

Prendidas por defecto. Que no le cambie la vida se mide en pares (abajo).

Vida en pares (256 × 1M, run 49359743594): **idéntica** en todas las métricas (B−A = 0). Sin Fran, lo nuevo solo
cambia lo que el nombrador siente y dice, no lo que ella hace.

## Etapa 31: ideas nuevas para mordidas, refugio, hambre de invierno y proyectos (2026-12-15) — todo apagado
Cinco ideas chicas, cada una por su lado, 256 pares × 1M en el bosque con objetos (A = sin la idea):

| idea | qué hace | resultado | |
|---|---|---|---|
| `SUSTO=0.5` | con un lobo pegado se sobresalta (más noradrenalina, elige más al azar) | malestar igual (z −0,7); mordidas −1,9 (z −1,6) | apagada: no alcanza |
| `GRASA=0.5` | lo que come de más estando llena se guarda y la alimenta con hambre | come −5 %, pero desmayos +6,4 (z 2,7), malestar alto +0,6; hambre de invierno igual | apagada |
| `LLUVIA_SUENO=0.5` | dormir mojada descansa menos (para que busque techo) | malestar +0,016 (z 8,2); duerme apenas más en cueva | apagada |
| `CREA_ALIVIA=0.1` | construir le baja la curiosidad (proyecto propio) | apila ×3,5, techos ×3, refugio armado ×3; malestar −0,008 (z −5,1) **pero** hambre +2,2 pts (z 5,7), desmayos +11,6 (z 5,0) | apagada |
| `DICC_PREVIO=50` (+`DICCIONARIO=0.001`) | el diccionario solo para palabras poco oídas | dice verdad 82,7 % vs 85,5 % | apagado |

Lo de `CREA_ALIVIA` enseña algo: baja el malestar porque le apaga a la fuerza la curiosidad al construir, no
porque viva mejor, y por eso deja de comer. Es justo el "alivio regalado" que las reglas no quieren. Los
proyectos propios tienen que nacer de que el refugio le sirva (menos frío, menos mordidas), no de un premio
puesto a mano. La grasa tampoco ayuda en invierno: con reserva come menos seguido y cuando se acaba se desmaya.
Runs: 49343927487, 49343942311, 49343958762, 49343971432, 49343987630.

## Una clase en vivo (2026-12-17): Claude le enseña como lo haría Fran

Una vida nueva de bosque con objetos (1M de ticks sola), y después ~21 días de su vida (21.000 ticks, unas 2 h
a ritmo 5) con Claude haciendo de Fran por las mismas órdenes del visor (`entrada.txt`): ir al lado de ella,
`nombrar` frío, llena, cansada, mañana o tarde **solo cuando era verdad y estaba despierta y a menos de 6**,
`contestar si/no` según si lo que decía era verdad, y `preguntar` cada tanto. Ningún modelo adentro: las mismas
palabras que tocaría un humano. Le dijo 453 palabras (mañana 156, llena 120, frío 115, tarde 57, cansada 5 en
la tanda larga, más ~40 de cansada a mano al principio).

Lo que pasó en la charla: dijo frases verdaderas («quieta frío lluvia», «fruta llena primavera», «cansada frío»)
y a «¿qué te pasa?» contestó cosas como «mañana frío», «norte llena borde», «baya llena mañana». Cuando dice una
de estas cinco palabras es verdad el 92–100 % de las veces, **pero eso ya pasaba desde el primer día** (frío 99 %,
llena 96 %, cansada 100 %, mañana 98 %, tarde 95 %): no lo trajo la clase.

Para ver si aprendió se agregó `angri examen MENTE.txt TICKS [--voc OTRA.txt]`: carga una mente, la deja vivir
sola y mide, con lo que cada palabra tenía asociado al empezar (congelado), qué tan bien separa los momentos en
que es verdad (AUC, como el nombrador). Con `--voc` se ponen las palabras de una mente en la vida de otra, así el
alumno y un control (la misma mente de antes que vivió los mismos 21.134 ticks sin Fran) se miden en los mismos
momentos. AUC con 200.000 ticks de examen:

| palabra | vida control: palabras del control | vida control: palabras de la clase | vida clase: control | vida clase: clase |
|---|---|---|---|---|
| frío | 0,877 | 0,854 | 0,863 | 0,831 |
| cansada | 0,879 | 0,869 | 0,941 | 0,930 |
| llena | 0,685 | 0,687 | 0,699 | 0,704 |
| mañana | 0,750 | 0,667 | 0,819 | 0,759 |
| tarde | 0,693 | 0,711 | 0,742 | 0,775 |
| ancladas | 28 de 50 | 33 de 50 | 29 de 50 | 31 de 50 |

Las cinco palabras no anclaron más que sin clase: frío y mañana quedaron peor, tarde algo mejor, llena y cansada
igual. Lo único que sube es el total de ancladas (+5 y +2), pero es una sola vida. Por qué: el nombrador ya le
dice estas palabras cuando son verdad (cada 4 ticks, miles de veces por día); 450 palabras más de Fran en 21 días
son poco al lado de eso, y casi todas caen en los mismos momentos que ya nombra. Para que una clase se note hace
falta enseñar lo que el nombrador **no** dice, o probarlo con `NOMBRA=False`. Con una sola clase no se puede decir
que sirva: para saberlo hay que repetirla en muchas vidas, y eso ya es un maestro con reglas (ver próxima etapa).

`ensenar.ps1` ahora usa `rust\datos-ensenar` por defecto: la `datos-fran` vieja (de 2026-12-03) no carga con la
mente de hoy (le falta la grasa).

## Etapa 41: la clase (un maestro con reglas) y un libro para aprender leyendo (2026-12-17)

**Qué es.** `CLASE=N`: cada N ticks, si está despierta, un maestro con reglas (las mismas que usó Claude en la
clase en vivo, sin ningún modelo) mira el mundo y le dice en frase una palabra que el nombrador **no** dice, junto
a otra verdadera que ya conoce: «muchas fruta», «mojada lluvia», «huye lobo». Le contesta sí o no a lo que dice,
también con las palabras nuevas. Las palabras de la clase son las 20 de la etapa 38 (números, tipos de objeto,
mojada, abrigada, crecida, mediodía, medianoche, sola, vacía, novedad, lejos, cerca) y 9 nuevas: acciones
(camina, huye, acerca), lugares del mundo (arriba, abajo, izquierda, derecha, centro) y animales (lobos: dos o
más). El nombrador sigue igual: así todo lo que sabe de estas palabras viene de la clase. `CLASE_VE=True` es el
control: mide estas palabras sin enseñarlas.

**El libro, pensando en leer Wikipedia.** Leer es aprender una palabra que nunca viviste por las palabras que la
acompañan. Con `CLASE_LIBRO=True` la mitad de las palabras de la clase (las de índice impar) no se dicen nunca:
el maestro las escribe en un libro, con las palabras verdaderas que había en ese momento. Una vez por día ella
lee el libro: lo que entiende de cada palabra leída es el promedio de lo que asocian las palabras que conoce,
pesadas por cuánto más de lo normal aparecen escritas con ella (PPMI, como en los modelos de texto clásicos).
Para leer un texto de verdad, lo que cambia es de dónde salen las cuentas «esta palabra aparece junto a esta
otra»: hoy las escribe el maestro mirando el mundo, después pueden salir de oraciones de Wikipedia. La lectura
en sí ya está y no necesita nada más: palabras ancladas en lo vivido más un texto alcanzan para darle sentido a
una palabra nueva. La vida no cambia con la clase (la mente usa las direcciones del nombrador, no lo que asocian
las palabras): `vida` da idéntico, y los tests pasan.

**Medido** (`palabras`, 64 vidas de 1M en el bosque con objetos, en pares contra el control `CLASE_VE=True`; la
vida da idéntica en `comparar`, 256 pares, z 0 en todas las métricas):

| variante | ancladas de siempre (60) | ancladas de la clase | AUC de las dichas | AUC de las solo leídas |
|---|---|---|---|---|
| `CLASE=20` | −3,1 (z −16) | +0,4 | +0,16 | (dichas) +0,17 |
| `CLASE=20 CLASE_LIBRO` | −3,1 (z −14) | +1,0 | +0,18 | +0,15 |
| `CLASE=4 CLASE_LIBRO` | −12,9 (z −30) | +4,5 | +0,26 | +0,14 |
| `CLASE=20 CLASE_FRASE` | +0,2 | +0,5 | +0,18 | (dichas) +0,19 |
| `CLASE=20 CLASE_LIBRO CLASE_FRASE` | +0,2 | +2,1 (z 17) | +0,20 | +0,16 |
| **`CLASE=4 CLASE_LIBRO CLASE_FRASE`** | **+1,5 (z 9)** | **+8,9 (z 52)** | **+0,36** | **+0,18** |

Sin `CLASE_FRASE` la clase le hacía perder palabras que ya sabía: oír una palabra le enseña que todas las demás no
son verdad, y la frase «mojada lluvia» oída de a una le decía «lluvia no» y después «mojada no». Oída entera (las
dichas hacia verdad, las demás sin tocar) no le quita nada, y hasta mejora las de siempre (la segunda palabra de
la frase es una que ya sabe). **Quedan prendidas `CLASE=4`, `CLASE_LIBRO` y `CLASE_FRASE`.** Las mejores:
mojada 0,85 y crecida 0,85 ancladas en casi todas las vidas, derecha y abajo 0,80; leyendo sin oírla nunca,
«muchas» llega a 0,77–0,81 y «sola» a 0,73. Las de lugar del mundo (arriba, izquierda, centro) no se entienden
leyendo (0,55–0,59): nada de lo que siente le dice en qué parte del mapa está, y el texto solo puede apoyarse en
lo que ya ancla. camina, pila, mediodía, medianoche, novedad y lobos casi no se pudieron medir (siempre o nunca
verdad). Runs: 50096033617, 50096043022, 50096051410, 50096059351, 50096067196 (comparar), 50100476760,
50100493963, 50100514128.

## Etapa 42: leer texto de verdad (Wikipedia), medido y apagado (2026-12-17)

`CLASE_TEXTO=textos/wikipedia.txt`: además del libro del maestro, lee ~140 artículos de la Wikipedia en español
sobre animales, clima y naturaleza (3,9 MB, 12.819 oraciones con alguna palabra suya; ver `rust/textos/LEEME.md`).
Parte el texto en oraciones, lo pasa a minúsculas sin tildes, reconoce sus palabras (con plurales y masculinos
simples: «frutas» → fruta, «mojado» → mojada) y cuenta, por oración, qué palabras que conoce van con cada una que
solo lee. Lo demás es igual que el libro del maestro (PPMI). `CLASE_TEXTO_SOLO=True`: solo del texto.

64 vidas de 1M en pares contra la clase de la etapa 41 (vida idéntica):

| variante | AUC de las solo leídas | AUC de todas |
|---|---|---|
| libro del maestro + Wikipedia | −0,090 (z −25) | −0,011 (z −17) |
| solo Wikipedia | −0,183 (z −43) | −0,022 (z −21) |

**Apagado.** Por qué: en un texto, las palabras que van juntas están relacionadas pero muchas veces son
**contrarias**: «mediodía» va con medianoche y noche, «arriba» con abajo, «izquierda» con derecha, «cerca» con
lejos. Entonces entiende cada palabra por su contraria (solo del texto: arriba 0,40, izquierda 0,41, huye 0,30,
debajo del azar). Además «sola» en el texto casi siempre es «solamente» y «una» es un artículo: el mismo
escrito, otro sentido. Lo que hace falta para leer de verdad (siguiente): que lo vivido corrija al texto (las
contrarias nunca son verdad a la vez en su vida: eso se puede usar para restar en vez de sumar), y separar los
sentidos de una palabra por el contexto. Runs: 50109305986, 50109323885, 50109341896, 50109359759.

De paso: una mente guardada con las 80 palabras de antes ahora carga (las 9 nuevas arrancan en cero).

## Etapa 43: lo vivido corrige al texto, medido y apagado (2026-12-17)

`CLASE_VIVIDO=True` (con `CLASE_TEXTO`): del texto saca, para cada par de palabras, cuánto van juntas (PPMI) y
cuánto **se usan en el mismo lugar** (tienen las mismas vecinas: coseno). De su vida saca, para los pares que
conoce, cuánto son verdad juntas (PMI vivida: muy negativa si nunca lo son). Ajusta con mínimos cuadrados cómo
se pasa de lo primero a lo segundo, y con eso predice, para cada palabra solo leída, qué tan juntas iría con cada
una que conoce: las que irían juntas suman, las contrarias **restan** (se le saca el promedio, así cuenta solo
cuál va más o menos junta). Nadie le dice la regla: la aprende de lo vivido, y sale clara (mismo lugar en el
texto: −0,63; casi todo lo que en el texto es intercambiable, en su vida nunca es verdad junto).

64 vidas de 1M en pares (vida idéntica):

| variante | AUC de las leídas, contra no leer texto | contra la etapa 42 (texto sin corregir) |
|---|---|---|
| libro del maestro + texto corregido | −0,008 (z −4,9) | **+0,082 (z 19)** |
| solo texto corregido | −0,173 (z −24) | +0,011 (z 1,7) |

Lo vivido arregla las contrarias: solo del texto arriba 0,40 → 0,56, izquierda 0,41 → 0,61, huye 0,30 → 0,50; y
sumado al maestro ya casi no empeora. Pero **leer todavía no mejora a no leer**: «una», «muchas» y «sola»
caen (0,43–0,48 solo del texto), porque en Wikipedia son otra cosa (artículo, cantidad cualquiera, «solamente»):
el mismo escrito con otro sentido, y eso lo vivido no lo corrige. **Apagado.** Lo que falta para leer: separar
los sentidos de una palabra por su contexto (qué vecinas tiene cada vez que aparece) antes de traducirla.
Runs: 50114247953, 50114265100, 50114281579.

## Etapa 44: separar los sentidos de una palabra por su contexto, medido y apagado (2026-12-17)

`CLASE_SENTIDO=True` (con `CLASE_TEXTO` y `CLASE_VIVIDO`): para cada palabra que solo lee, junta las oraciones
del texto donde aparece y las parte en **dos sentidos** (2-medias sobre qué palabras conocidas tiene cada
oración, sin azar). Se queda con el sentido cuyas oraciones **se parecen más a su vida** (sus palabras conocidas
son verdad juntas en lo vivido) y la lee solo con esas. Antes se probaron dos maneras de pesar oraciones (tirar
las que no se parecen: se queda sin datos; pesar con exponencial: unas pocas lo dominan); las dos peor.

64 vidas de 1M en pares (vida idéntica):

| variante | AUC de las leídas, contra no leer | contra la etapa 43 |
|---|---|---|
| maestro + texto corregido + sentidos | −0,004 (z −2,4) | +0,003 (z 3,2) |
| solo texto corregido + sentidos | −0,179 (z −24) | −0,007 (z −3,0) |

Mejora arriba (0,60) e izquierda (0,63) un poco sobre no leer, empeora cerca (0,58 contra 0,65), y del texto solo
«una», «muchas», «sola» siguen en 0,42–0,46. **Apagado.** Lo que se aprendió en las etapas 42–44: el problema no es
solo el sentido. Estos ~140 artículos casi nunca describen una escena como las que vive ella (un animal solo, de
noche, al lado del agua, a la izquierda de algo); hablan de especies, de historia, de geografía. Con ese texto
la lectura sola queda cerca del azar, y sumada al libro del maestro (que sí escribe sus escenas) no agrega. Para
que leer le sume hace falta texto que cuente escenas (cuentos, descripciones, relatos de naturaleza) o mucho más
texto. La maquinaria (leer, corregir con lo vivido, separar sentidos) queda lista detrás de sus llaves.
Runs: 50120114264, 50120132357, 50120149162.

## Etapa 45: leer cuentos y fábulas, prendido (2026-12-17)

`textos/cuentos.txt` (0,9 MB, dominio público, ver `rust/textos/LEEME.md`): *Cuentos de la selva*, *Anaconda* y
*Cuentos de amor de locura y de muerte* de Quiroga, 181 fábulas de Esopo y 67 de Iriarte. A diferencia de la
Wikipedia, cuentan **escenas**: un animal solo, de noche, junto al río, que huye, que está cerca de otro.

64 vidas de 1M en pares contra la clase sin texto (vida idéntica):

| variante | AUC de las leídas | AUC de todas |
|---|---|---|
| **cuentos + lo vivido corrige (`CLASE_VIVIDO`)** | **+0,015 (z 8,3)** | **+0,002 (z 7,0)** |
| cuentos + lo vivido + sentidos | +0,014 (z 7,9) | +0,002 (z 6,5) |
| solo cuentos + lo vivido (sin el libro del maestro) | −0,124 (z −18) | −0,015 (z −14) |

**Primera vez que leer le suma.** arriba 0,57 → 0,65, izquierda 0,59 → 0,65; las demás igual. Solo de los cuentos
(sin el maestro) todavía no alcanza, pero es mucho mejor que solo de la Wikipedia (+0,049, z 14,5): «una»,
«muchas», «sola» pasan de 0,43–0,48 a 0,47–0,55. Separar sentidos no agrega: queda apagado.
**Quedan prendidos `CLASE_TEXTO=textos/cuentos.txt` y `CLASE_VIVIDO=True`** (si el texto no está en la carpeta
donde vive, avisa y sigue sin leer). La Angri del i5 no cambia: vive con la config de su carpeta.
Runs: 50136257183, 50136275177, 50136289436, 50136308247.

## Etapa 46: palabras nuevas del texto, medido y apagado (2026-12-17)

`CLASE_NUEVAS = k`: al leer los cuentos cuenta en cuántas oraciones aparece cada palabra que **no está en su
lista** y toma las k que más aparecen sin ser de las más comunes (más de 15 oraciones y menos del 1 %; nadie le
dice cuáles). A cada una le da sentido igual que a las solo leídas (lo vivido traduce lo que dice el texto) y
además entran como contexto: "se usan en el mismo lugar" se mide sobre todas las palabras del texto, no solo
sobre las 89 suyas. `angri palabras` y `angri examen` muestran a qué palabras suyas se parece cada nueva.

Encuentra 290 con k = 300 (león, cazador, asno, madre, cabeza, tiempo, aquí...). 64 vidas de 1M en pares contra
la config de la etapa 45 (vida idéntica; con k = 0 la tabla es la misma bit a bit):

| variante | AUC de las leídas | AUC de todas |
|---|---|---|
| 300 palabras nuevas | −0,010 (z −15) | −0,001 (z −12) |
| 1000 palabras nuevas | −0,009 (z −14) | −0,001 (z −9) |

**Peor, apagado.** Las que más pierden son las que había ganado con los cuentos: arriba −0,015, izquierda −0,017.
Por qué: las palabras nuevas que más aparecen son de relleno ("otra", "entre", "tiempo", "también", "siempre"),
están en todas las escenas y hacen que todas las palabras parezcan "usarse en el mismo lugar": el coseno pierde lo
que distinguía arriba de abajo. Y lo que entiende de cada nueva no dice nada medible (no hay en su mundo un león
ni una madre que sean verdad): sale parecido a las palabras más frecuentes de su vida ("fresca", "frío",
"mañana"). Para que una palabra nueva signifique algo tiene que haber, en su vida, algo de qué sea verdad.
Runs: 50156577791 (control), 50156594766, 50156613035.

## Etapa 47: el bosque crece (ratones, ranas, colmenas), prendido (2026-12-17)

En la etapa 46 las palabras nuevas de los cuentos no podían significar nada porque en su mundo no había nada de
qué fueran verdad. Ahora el bosque tiene (`MUNDO_NUEVO`, con su propio azar: el resto del mundo sigue igual) cosas
de las que los cuentos hablan mucho: **ratones** (128 veces en los cuentos) que andan por el bosque y la llanura y
se escapan si se acerca, **ranas** (92) en la orilla del río, y **colmenas** (abeja 107, miel 45) en el bosque:
la miel alimenta como una fruta grande, pero 6 de cada 10 veces las abejas pican (duele como una espina) y la miel
tarda 3000 ticks en volver. Nadie le dice qué son: la mente los siente con átomos que ya existían y estaban libres
("me acerco / me alejo de algo que se mueve", y "me acerco / me alejo de una colmena"). Palabras nuevas: raton y
abeja solo leídas (libro del maestro + cuentos), rana y miel dichas por la clase.

Vida (128 pares × 1M, `medir.yml` run 50160759579), contra el bosque de antes:

| métrica | antes | con lo nuevo | z |
|---|---|---|---|
| malestar | 0,237 | 0,232 | −2,6 |
| % hambre | 13,2 | 11,8 | −2,8 |
| desmayos | 53,7 | 46,0 | −2,7 |
| heridas | 131 | 182 | +17,8 (las picaduras) |

Palabras (64 vidas × 1M): las 4 nuevas quedan ancladas: raton 0,90, rana 0,95, abeja 0,90, miel 0,94 (AUC). Las
de antes no cambian (todas +0,001, z 0,4; leídas −0,004, z −1,1). Raton y abeja las aprende **sin oírlas nunca**,
leyendo; pero sale del libro del maestro, no de los cuentos: sin los cuentos dan lo mismo (raton 0,91, abeja 0,89).
**Prendido** (`MUNDO_NUEVO = True`; la vida con la llave apagada es idéntica bit a bit; guardar y retomar
idénticos). La Angri del i5 no cambia: vive con la config de su carpeta.
Runs: 50160709782 (palabras sin lo nuevo), 50160727264 (con), 50160743683 (con, sin cuentos), 50160759579 (vida).

## Etapa 48: palabras que solo enseñan los cuentos, medido y apagado (2026-12-17)

Idea: que los cuentos le enseñen algo que el maestro no escribe. Tres palabras nuevas de cosas que desde la
etapa 47 existen en su bosque: **colmena** (ve una), **picadura** (la picaron hace menos de 20 ticks) y **salta**
(una rana a 2 o menos, que se le escapa a los saltos). Con `PALABRAS_CUENTO = True` no se las dice nadie ni van al
libro del maestro: lo único que tiene de ellas es en qué oraciones de `textos/cuentos.txt` aparecen (colmena ~20,
picadura ~6, saltó/salto ~20). La verdad solo se usa para medir.

Medido con 64 vidas × 1M (palabras.yml), AUC media de cada palabra:

| | colmena | salta | picadura |
|---|---|---|---|
| con cuentos | 0.23 | 0.35 (38 vidas) | sin medir (muy rara) |
| sin texto | 0.50 | 0.50 | – |

Las palabras de antes no cambian (leídas −0.0006, z −1.1) y la vida es idéntica (128 pares).
**Los cuentos le enseñan, pero al revés**: lo que leyó apunta lejos de donde está la cosa. Son muy pocas
oraciones y hablan de colmenas en árboles, con osos y miel, de saltos de otros animales: lo que va junto en el
texto no es lo que va junto en su vida. Apagado. Corridas: control 50183347225, con cuentos 50183352116, sin
texto 50183357203, vida 50183361930.
