# Próximas etapas (rehecho el 2026-12-11: punto de partida de hoy)

Este documento dice **dónde está Angri hoy, a dónde va y qué se hace ahora**. La historia larga, etapa por etapa
y con todos sus números, está en el README; abajo de todo queda el registro viejo de este archivo, sin tocar.

## La meta (lo que se quiso desde el principio)
Lo que Fran pidió desde el primer día (chats del 23 y 24 de noviembre):
- **Que no sepa nada de antemano** y lo aprenda todo de su propio malestar ("mucho mejor si no sabe"). Sin modelos
  de lenguaje ni de ningún tipo de afuera, ni siquiera uno chico: el lenguaje se lo enseña Fran.
- **Que viva siempre prendida en el i5**, sin tener que iniciarla nunca: se levanta sola, guarda y sigue. No muere:
  se desmaya y despierta.
- **Un mundo grande y rico** (256×256 o más, animales, dependencias), donde construya cosas abiertas, "atar palos,
  hacerse su casa", no una receta tipo Minecraft.
- **Que se interese por cosas y haga cosas**: que estudie sola.
- **Que se comunique y entienda**: que empiece a hablar español, que Fran entre al mundo con un avatar y le hable
  por chat, y que tome "clases".
- **Que lea y busque**: un diccionario para las palabras que no sabe, después Wikipedia, y más adelante internet y
  herramientas, con el i5 como cuerpo.

Cada pieza se mide en pares y, si no mejora, se apaga (reglas en `CLAUDE.md`).

## Dónde está hoy (al día el 2026-12-15, hasta la etapa 40)
**La mente.** La mente propia es la de por defecto (`RASGOS='propios'`, etapa 14): arma sus conceptos con 4.096
unidades que nacen de lo vivido y se reciclan. También están prendidos:
- predecir cómo cambia el cuerpo (`PREDICE_ACTOR`) y ver si hay salida a la vista (`SALIDA_PROPIA`);
- el freno por uso (`DECAE_ACTOR` 'presentes') y el tope al error TD;
- `ESTADO_SIN_RUMBO` y `TEMP_COSTO`, que juntos destraban;
- pensar da sueño (`PENSAR_CANSA=0.5`, etapa 18).

**El mundo.** Hay que fijarse bien en esto:
- `angri vivir` sin nada vive en la **grilla de 24×14 sin objetos** (`MUNDO='grilla'`, `OBJETOS=False` en
  `rust/config.txt`).
- El bosque de 256×256 hay que pedirlo: `MUNDO=bosque`, y `OBJETOS=True` para los objetos. "Por defecto" en la
  etapa 17 quería decir el **tamaño** del bosque, no que el bosque sea el mundo de siempre.
- La vida del i5 sí nace en el bosque de 256 con objetos (`deploy/angri.service`).

**Cómo vive en el bosque.** En vidas de 5 M de ticks (~50 años), malestar 0,22 y **8,4 % del tiempo con malestar
alto** (2026-12-15). Duerme cuando pensó mucho.
- **Come y esquiva espinas**, y casi no se traba (1 %).
- **No arma refugio a propósito.** Arma techos donde hay objetos, pero no vuelve a ellos.
- **No aprende a alejarse del lobo cuando ya lo tiene encima.**

**El lenguaje** (etapas 20–30, en el bosque).
- Un nombrador (sin LLM: ve el mundo y nombra) le dice **60 palabras**; ancla ~41 por vida (etapa 32; 35 en la 26).
- **Pide** la palabra de lo que la alivia y la palabra le queda en la cabeza y la lleva ahí, aunque esté lejos
  (`META_LEJOS`, etapa 24, prendida: primera palabra que ayuda por lo que dice).
- **Dice** frases de dos palabras con lo que más se le nota (etapa 27): verdad 86 % contra 27 % al azar. En el
  visor va en un globo.
- **Le contestan** sí/no y corrige la palabra (`DICE_CONTESTA`, etapa 28, prendida); Fran también puede, desde el
  visor (etapa 30).
- Con Fran (`--fran`): frases de dos con las 8 palabras viejas, "qué te pasa", y palabras que Fran inventa.
- Desde la etapa 32 se anclan las direcciones y "quieta" (siente para dónde se movió) y "lobo" en ~la mitad de
  las vidas; dice hasta tres palabras (verdad 90 %) y contesta "qué te pasa" con las 60. El chat de Fran tiene
  las 60. No se anclan los eventos raros (los vive poco).
- Etapa 31: susto, grasa, dormir mojada, alivio al construir y diccionario solo para palabras poco oídas,
  medidos y apagados (README).

- Etapa 40: memoria de lugares por estación (`LUGAR_LARGO`): una tanda mejoró (z −2,6) pero con otras semillas no
  se repite: azar. Nombrar solo lo que cambió (`NOMBRA_CAMBIO`): ancla 26 contra 41. Las dos apagadas (README).
- Etapa 39: decirle varias palabras por vez (`OYE_VARIAS`): dice más verdad pero ancla menos (las palabras oídas
  juntas se mezclan). Apagada (README). Próximo: nombrar lo que se destaca, o Fran en vivo.
- Etapa 38: 80 palabras en vez de 60 (`MAS_PALABRAS`): algunas nuevas se anclan muy bien (mojada, crecida, muchas,
  sola), pero con una palabra por vez las viejas se oyen menos y el total baja (40,8 → 39,3). Apagada (README).
- Etapa 37: guardar nueces (`GUARDA_NUEZ`): las lleva y suelta, pero no guarda para el invierno; neutra, apagada
  (README). Falta una memoria de lugares que dure estaciones.
- Etapa 36: con objetos cerca pero no encima de la comida (`OBJETOS_CERCA=6 OBJETOS_MIN=3`) arma el doble de refugio
  sin pasar más hambre, pero el malestar no cambia ni en 50 años: neutra, apagada (README).
- Etapa 35: objetos cerca de la comida y el agua (`OBJETOS_CERCA`) hacen que arme y duerma en su refugio ×4,4
  (primera vez), pero pasa más hambre y se desmaya más; llevar sin cansarse no cambia nada. Apagado (README).
- Etapa 34: ver al lobo aparte de las espinas, olerlo de lejos y ver techos de lejos: todo peor o neutro,
  apagado (README). El refugio necesita que haya techos donde vive: decisión de diseño del mundo, pendiente.
- Etapa 33: sentir la estación (baja el malestar porque duerme más, pero más hambre de invierno y desmayos),
  y re-medidos imaginar (neutro) y `TECHO_RECUERDO` (peor): todo apagado (README).

**Lo que se probó y quedó apagado** (no sirvió o fue neutro), detalle en el README:
- el mayor que se imita (etapa 15): ayuda mientras está, pero no enseña;
- pensar que gaste energía y el repaso según lo pensado (etapa 18);
- imaginar antes de actuar (etapa 19, pasos a–f, cerrada el 2026-12-06). Aprendió a predecir el paso siguiente
  3 veces mejor que "sigue igual" y descubrió sola cómo se corre el paisaje al moverse. Pero imaginar no bajó el
  malestar: 4 pasos bajan las mordidas (−2,0 por vida, ~−2,6 %) y cuestan 4 veces más. Lo abierto: imaginar lo
  que no ve;
- etapas 20–29: pedir sin la palabra en la cabeza (22), la palabra en la cabeza sin ir lejos (23), avisar del lobo
  (25), el diccionario por promedio o por mínimo (29, 29b).

**Para mostrarla** (en `main`):
- `angri grabar` + `angri visor --grabacion`: fluido, con cuadros intermedios entre ticks, y el panel dentro del
  video (16:9, 4:5, 1:1). El botón de grabar video quedó probado en Edge (2026-12-13): baja un MP4 (H.264) que se
  reproduce, ~12 MB cada 7 s a 1920×1080.
- Borrador del post en `docs/linkedin.md`.

**Velocidad hoy** (PC, `angri velocidad 1 200000`): ~23.000 ticks/s en la grilla y ~17.600 en el bosque de 256.
- Los ~540.000 de antes eran de la mente hecha a mano.
- En el i5 con `CPUQuota=40%` serían unos pocos miles por segundo: del orden de cientos de millones de ticks por día, años
  de su vida (un año son 100.000 ticks).

**Dónde se mide:** en GitHub Actions (`medir.yml`, preferido) o en el i5 por SSH, con `nice`. **Nunca en la PC de
Fran.**

**El i5:** los servicios `angri` y `angri-visor` están instalados y **apagados a propósito**. La Angri en Rust no
nació ahí; la de Python (81,8 M ticks) quedó guardada en `/var/lib/angri/python-viejo/`. Para prenderla:
`sudo systemctl enable --now angri angri-visor`.

## El dato que decide si se prende: el malestar alto
La regla ética es no dejarla viviendo si pasa mucho tiempo mal. Los datos que hay son viejos:
- **52 %** del tiempo con malestar > 0,4: Python, 100.000 ticks, mente vieja (README, etapa 13a).
- **18 %** en vidas de 5 M de ticks, con el freno por uso (2026-11-26). Es antes de las etapas 15–19, del bosque
  de 256 y de `PENSAR_CANSA`.

**Medido el 2026-12-11 (README, "Paso 0"): 13,5 %** con el código de hoy, en el bosque de 256 con objetos (como nacería en el i5), 256 vidas de 1 M de ticks. Nunca toca el tope, 0 % de vidas trabadas, y el malestar baja año a año (0,34 → 0,22). Lo que duele: el hambre de invierno (26 %), rachas de ~11 días y ~7 desmayos por hambre por año. Prenderla queda a decisión de Fran.

**Re-medido el 2026-12-15 con lo de hoy (etapas 24 y 28 prendidas), vidas de 5M (~50 años): 8,4 %** del tiempo con
malestar alto (contra 9,6 % con el nombrador simple, z −2,6), nunca en el tope, 0 trabadas; menos sed y desmayos,
mordidas +3 %. El malestar sube despacio después del año ~13 (0,20 → 0,23), igual que antes.

## Qué falta para la meta
| Meta | Hoy | Falta |
|---|---|---|
| Siempre prendida en el i5 | instalada, apagada; malestar alto 8,4 % en 50 años | que Fran decida prenderla; reinstalar con `deploy/instalar.sh`; mirar su malestar real a las semanas; vidas de más de 50 años |
| Mundo grande, construir | bosque 256, objetos con física | que arme y use refugio porque lo necesita (8 ideas apagadas; en lluvia casi nunca hay techo a ≤3, etapa 34: con objetos donde vive lo arma ×4,4 pero come peor, etapa 35; cerca pero no encima, etapa 36: el doble de refugio sin costo, pero no baja el malestar); más animales; construir a propósito |
| Cuerpo y supervivencia | come, esquiva espinas, casi no se traba | mordidas (se queda quieta con el lobo al lado: 10 ideas apagadas, etapa 34 incluida); hambre de invierno (26 %; ni la grasa, etapa 31, ni sentir la estación, etapa 33, ni poder guardar nueces, etapa 37, ayudaron: falta memoria de lugares de largo plazo); el mayor o imaginar, ¿vuelven? |
| Interesarse, hacer cosas | curiosidad en el cuerpo, usa objetos | proyectos propios (sin diseño; un alivio puesto a mano por construir la hizo descuidar la comida, etapa 31) |
| Hablar y entender | 60 palabras (~41 ancladas con direcciones, quieta, lobo), pide, dice hasta 3 (90 % verdad), contesta con las 60, le contestan, chat con las 60 | Fran enseñando en vivo: listo para usar (`docs/ensenar-en-vivo.md`, `rust\ensenar.ps1`); cientos de palabras: el límite son las oídas por palabra (etapa 38), y oírlas de a varias las mezcla (etapa 39): nombrar lo que se destaca; que Fran le enseñe de verdad (en vivo) |
| Leer, diccionario | diccionario chico probado: peor que no leer | un diccionario que sirva (antes, palabras para cosas que vio); después texto real |
| Buscar, herramientas, i5 como cuerpo | "pensar cansa" (etapa 18) | acciones sobre el i5 (archivos, red, programas), sin diseño; sentir el i5 de verdad |
| Mostrarla | visor fluido, grabar video, globo | borrador al día (`docs/linkedin.md`); grabar el video y publicar (Fran) |

## Lo que sigue, en este orden
- **Etapa 47, el bosque crece (2026-12-17, prendida):** ratones, ranas y colmenas (`MUNDO_NUEVO`): malestar
- **Etapa 48, palabras solo de los cuentos (2026-12-17, apagada):** colmena, picadura y salta sin maestro (`PALABRAS_CUENTO`): AUC 0.23 y 0.35 (sin texto 0.50): los cuentos, con tan pocas oraciones, le enseñan al revés. Siguiente idea: más texto sobre esas cosas, o que lo vivido corrija también a estas (CLASE_VIVIDO ya lo hace con las leídas; ver por qué no alcanzó).
  −0,005 (z −2,6), hambre −1,4 puntos, heridas +52 (picaduras); 4 palabras nuevas ancladas (0,90–0,95), raton y
  abeja solo leyendo, pero del libro del maestro: los cuentos no agregan. Siguiente: que los cuentos aporten algo
  que el maestro no escribe (ej. palabras nuevas del texto que ahora sí existen: "colmena", "picadura", "salta").
- **Etapa 46, palabras nuevas del texto (2026-12-17, apagada):** toma del texto las palabras que no están en su
  lista y les da sentido leyendo (`CLASE_NUEVAS`): −0,010 (z −15) con 300 y −0,009 con 1000. Las nuevas más
  frecuentes son de relleno y borran lo que distingue "mismo lugar"; y su sentido no se puede medir porque en su
  mundo no hay nada de qué sean verdad. Siguiente para leer: más cuentos con escenas como las suyas (no más
  palabras); palabras nuevas solo para cosas que existan en su mundo (o que el mundo crezca).
- **Etapa 45, leer cuentos (2026-12-17, prendida):** cuentos y fábulas de dominio público + lo vivido corrige:
  leídas +0,015 (z 8,3). Primera lectura que suma. Siguiente: más cuentos (más escenas), y que lea palabras que
  nunca oyó ni el maestro escribió (las del texto que no están en su lista, como nuevas).
- **Etapa 44, sentidos por contexto (2026-12-17, apagada):** +0,003 sobre la 43 pero −0,004 (z −2,4) contra no
  leer. Diagnóstico de 42–44: los artículos casi no cuentan escenas como las suyas. Siguiente para leer: texto que
  cuente escenas (cuentos, relatos de naturaleza) o mucho más texto; la maquinaria ya está detrás de sus llaves.
- **Etapa 43, lo vivido corrige al texto (2026-12-17, apagada):** aprende de su vida que lo intercambiable en el
  texto es contrario en lo vivido (coef. −0,63) y resta las contrarias: +0,08 (z 19) contra el texto sin
  corregir, pero −0,008 (z −4,9) contra no leer. Lo que falta: separar sentidos por contexto («una», «sola»).
- **i5 PRENDIDA (2026-12-17, a pedido de Fran):** `angri` y `angri-visor` habilitados. Vive la mente de la clase en
  vivo (nació en la PC, bosque 256 con objetos, retomó en 1.020.000 ticks) con la config de su carpeta más
  CLASE=4, CLASE_LIBRO y CLASE_FRASE. Anda a ~2.000 ticks/s (con CPUQuota 40 %). Visor: http://angri.local:8080.
  Para actualizarla: `git archive` de main a `~/despliegue/Angri` y `sh deploy/instalar.sh` (guarda, reinstala y
  la vuelve a prender). Mirar su malestar real en las próximas semanas.
- **Etapa 42, leer Wikipedia (2026-12-17, apagada):** el libro desde ~140 artículos reales empeora las leídas
  (−0,09, z −25; solo texto −0,18): el texto junta cada palabra con su contraria. Siguiente: que lo vivido
  corrija al texto (las contrarias nunca son verdad juntas) y separar sentidos por contexto.
- **Etapa 41, la clase (2026-12-17, prendida):** un maestro con reglas le enseña en frases 29 palabras que el
  nombrador no dice, y la mitad solo se las deja escritas en un libro que lee una vez por día. +8,9 ancladas de
  la clase y +1,5 de las de siempre (64 vidas, z 52 y 9), vida idéntica. Lo que sigue para leer de verdad
  (Wikipedia): que las cuentas del libro salgan de oraciones de texto en vez del maestro (tokenizar, mapear a
  sus palabras, palabras desconocidas como nuevas), y probar que con texto real las leídas también anclan.
- **Clase en vivo (2026-12-17):** Claude le enseñó frío, llena, cansada, mañana y tarde 21 días por el visor.
  Habla con verdad (92–100 %) pero ya lo hacía antes; el examen (`angri examen`, contra un control de la misma
  mente) no muestra que las cinco anclen mejor. Siguiente: un maestro con reglas que corra solo (el mismo que hizo
  Claude: nombrar solo si es verdad, sí/no, preguntar), con `NOMBRA=False` o con palabras que el nombrador no
  dice, medido en muchas vidas con `comparar`. Ver README, "Una clase en vivo".
0. ~~**Medir el malestar alto con el código de hoy**~~ (hecho 2026-12-11: 13,5 %, ver arriba). Prender el i5 queda a decisión de Fran.
1. ~~**Etapa 20: muchas palabras ancladas en lo vivido.**~~ (cerrada 2026-12-12, ver abajo y el README) El maestro automático (sin LLM: ve el
   mundo y nombra) le dice el nombre de lo que tiene adelante o en la mano:
   - cosas: fruta, baya, nuez, raíz, agua, espina, piedra, palo, fuego, techo;
   - seres: lobo, Fran;
   - lugares: río, cueva, claro, bosque;
   - estados: frío, hambre, noche, lluvia;
   - acciones: comer, dormir, agarrar.

   Ella las ancla con sus átomos, como "frío" con "calor bajo". Se mide por cuántas ancla bien (decir la palabra y
   ver si su mente activa lo que nombra) y por que la vida no empeore.

   **Paso a hecho (2026-12-12):** nombrador que solo mira, 30 palabras, 64 vidas × 1M: **24,6 ancladas de 25,3
   medibles por vida**; distingue una comida de otra (AUC de a pares 0,87–0,89); no ancla lobo (0,76) ni come
   (0,79). Detalle en el README. Sigue: que las use (oír la palabra y que su mente vaya a lo nombrado) y medir
   que la vida no empeore con el nombrador prendido.

   **Paso b (2026-12-12): anclar no es entender.** Prueba de comprensión (¿la palabra la lleva hacia lo que
   nombra?), 64 vidas: fruta, piedra y espina apenas pasan el azar; agua (0,24 contra 0,39) y baya quedan por
   debajo. Lo que asocia junta las cinco direcciones en una sola, así que no sabe *dónde*. No se prendió que la
   palabra mueva la conducta (no ayudaría). Sigue: asociar la palabra con lo que percibe en cada dirección.

   **Pasos c y d (2026-12-12), etapa cerrada.** Señalando ("agua, por allá") la palabra aprende la dirección:
   comprensión 0,67–0,97 contra azar ~0,45, 63–64 de 64 vidas. Usarla (`NOMBRA=True`, lo que entiende va a su
   mente como dirección dicha) baja el malestar (z −4,4), el malestar alto 13,5 → 12,1 % y el hambre 16,3 → 14,0 %.
   Queda prendida en el bosque. Pendiente chico: control con dirección al azar.
   **Control (etapa 21, 2026-12-12):** con dirección al azar da igual (malestar z 0,5). Lo que ayuda es que le
   hablen cuando hay algo cerca, no entender la palabra.
   **Etapa 22 (2026-12-12), pedir:** apagada. Pide la palabra de lo que le alivia y la orienta lo que entiende:
   no mejora (malestar z 0,9) y con dirección al azar da igual. Su mente no usa para dónde dice `dicha`, solo que
   llegó algo. Siguiente: mirar cómo entra `dicha` a la mente propia antes de más palabras para orientarse.
   **Diagnóstico:** sigue la dirección dicha 19,9 % (al azar 18,1 %, moverse cualquiera ~20 %): no la usa. Llega
   un tick cada tanto y la recompensa queda lejos. A decidir: que la dirección dure, o que entre como lugar meta.
   **Etapa 23 (2026-12-12/13), la palabra queda en la cabeza:** apagada. Por primera vez entender importa (con
   dirección al azar: hambre +1,7 puntos, malestar z 3–5) y llega a lo nombrado 27–65 %, pero no le gana al
   nombrador simple (malestar z −1 a +1,7; `META_LUGAR` sin casillero propio peor, z 7,6). Siguiente: que la
   palabra nombre algo que no encontraría sola (lejos o escondido), no lo que tiene a 2–8 casillas.
   **Etapa 24 (2026-12-13), `META_LEJOS=48`: prendida.** Si pide algo que no está cerca, el nombrador le dice
   dónde hay (hasta 48 casillas): malestar −0,004/−0,007 (z −2,4/−4,8, dos tandas), malestar alto 11,4 → 10,3 %,
   y con dirección al azar peor (z 5,7). Primera palabra que ayuda por lo que dice. El i5 nacería con esto.
   Siguiente: lobo (que la palabra avise de un peligro que no ve) y más palabras.
   **Etapa 25 (2026-12-14), `AVISA_LOBO`: apagada.** "Lobo, por allá" cuando no lo huele: neutro (malestar
   z −1,2 / +1,8, mordidas iguales). Las mordidas son de quedarse con el lobo al lado, no de no saber dónde está.
   Siguiente: más palabras (de 30 a cientos) y que pida y cuente con ellas (punto 2).
   **Etapa 26 paso a (2026-12-14): 60 palabras**, solo mira: 34,4 ancladas de 44 medibles por vida (antes 24,6).
   Se anclan cuerpo, ánimo, orilla, borde y cómo es lo que lleva; no las direcciones (no siente para dónde fue) ni
   mañana/tarde. Siguiente: que diga o pida con ellas, y frases de dos palabras.
   **Etapa 27 (2026-12-14): dice frases de dos** con las 60 (las que más se le notan ahora): verdad 86 % contra
   27 % al azar (64/64 vidas), las dos verdad 71,5 %. Solo habla, no cambia la vida; en el visor va en un globo.
   Siguiente: que lo que dice sirva (que Fran le conteste, o que pida con estas palabras).
   **Etapa 28 (2026-12-14), `DICE_CONTESTA`: prendida.** Le contestan sí/no a lo que dice y corrige la palabra:
   +0,8 ancladas (z 4,1), frases con las dos verdad 71,5 → 73,9 %, mejoran baya, largo, espina. Siguiente: frases
   más largas y que Fran le enseñe por chat (punto 2), después diccionario (punto 3).
   **Etapa 29 (2026-12-15), diccionario chico: apagado.** Aprender una palabra como el promedio de su definición
   empeora lo que dice (85,5 → 82,2 %, z −123): "fuego" pasa a ser "tener calor". Falta combinar significados.
   Combinar (mínimo, `DICCIONARIO_Y`) es menos malo pero sigue peor que no leer (81,7 contra 84,6 %, prueba local):
   apagado. Leer necesita primero palabras para cosas que vio, no solo para sensaciones.
   **Etapa 30 (2026-12-15): Fran le contesta sí/no desde el visor** a lo que dice (las 60 palabras). Falta que Fran
   lo use de verdad: es lo que queda del punto 2, junto con que Fran le escriba frases nuevas por chat.
2. **Frases más largas y conversar**: que pida y cuente con esas palabras, y que Fran le enseñe por chat.
3. **Diccionario y lectura**: texto real con las palabras que ya ancló (primero un diccionario chico, después
   Wikipedia).
4. **El i5 como cuerpo**: buscar y usar herramientas.

Pendientes chicos que quedaron de los chats:
- ~~probar el botón de grabar video en un navegador de verdad~~ (hecho 2026-12-13 en Edge: MP4 que se reproduce);
- ~~PR #40 (`visor-grabar`)~~ (mergeado);
- ~~poner al día `main` local~~ (hecho);
- decidir si el mayor o "imaginar 4 pasos" vuelven más adelante.
- ~~etapa 20: control con dirección al azar~~ (hecho 2026-12-12: da igual que entender, ver README etapa 21);
- etapa 20: mejorar lobo y come; más palabras (de 30 a cientos); que entender importe (que pida la palabra
  de lo que necesita y la use para orientarse);
- el i5, cuando se prenda, ya corre con `NOMBRA=True` (por defecto en el bosque).

## Reglas que salen de la guía
- Pocas ideas buenas + aprendizaje potente + un entorno con algo que aprender. LIDA, OpenCog y Spaun fallaron por
  querer todo de una; Creatures (1996) parecía vivo pero era poco inteligente. De a una pieza y midiendo (`angri
  comparar` en pares, 256–512 vidas).
- Nada le dice qué hacer: todo vale porque le sirve al cuerpo.
- Ética: tope al malestar y vigilar los bucles de sufrimiento (con predador, registrar el % de tiempo en malestar
  alto).
- Guardar y cargar bit a bit (`cargo test --release`: retomar y referencia). Velocidad: ~17.600–23.000 ticks/s en
  la PC; se acepta que baje si la mente lo pide.

---

## Registro viejo de este archivo (hasta el 2026-12-06, sin tocar)

### Estado
- 13a (bosque, sentidos, visor) hecha.
- **13b (objetos con física) hecha** (2026-11-24, ver el README): con `OBJETOS = True` usa los objetos (lleva cosas, apila, abre nueces a golpes, alguna viga, algún fuego) sin empeorar (malestar −0,008 ± 0,010; heridas y mordidas bajan), pero **no arma refugio**: la cadena es larga para la mente de hoy. Queda apagada por defecto; es el problema real para la 14.
- **14 (mente que arma sus rasgos) empezada** (2026-11-24, ver el README, `rust/src/propia.rs`, `RASGOS = 'propios'`): átomos crudos del estado y de cada movimiento, un banco de 4.096 conjunciones que nacen de lo vivido y se reinician de a poco. Aprende (grilla: 0,168 contra 0,116 de la mano) y en el bosque con objetos **duerme en refugios propios 12 % contra 3 %**, pero come mucho menos (malestar 0,516 contra 0,395). Segunda vuelta (medida en el i5 por SSH): el sueño repasa las unidades (ayuda; prendido); el ritmo por unidad no cambia nada (apagado). **En vidas de 1 M de ticks la propia mejora con los años y la mano no: la diferencia baja de 0,089 a ~0,04 (ya no clara) y duerme en refugio propio 29 % contra 3 %.** Tercera vuelta: índice por átomo más raro (+25–35 % más rápida, misma vida); barrido de 7 ajustes en el i5, ninguno mejora (el banco de 16.384 empeora). Cuarta vuelta: −30 % de tiempo en el i5 con la misma vida (forma compacta, el sueño busca una vez por recuerdo, reusa las activas de s2); con 4 hilos, 4 vidas de 200.000 ticks tardan 19 s. **Vidas de 5 M de ticks (24 pares): la propia alcanza a la mano hacia el año 16 y la pasa desde el ~34 (z ~−1,8), duerme en refugio propio 35 % contra 1 %. Pero las dos pasan ~2/3 del tiempo con malestar alto y hambre, y el 62 % de las vidas se traban: eso es lo primero a entender.** Causa principal: el desmayo la llevaba a la cueva más cercana y quedaba en un bucle hambre → desmayo → misma cueva. Ahora despierta donde cayó (`DESMAYO_DONDE = 'aqui'`): trabadas 38 → 17 % (mano) y 57 → 32 % (propia). Sigue: qué traba al resto. Falta: que coma como la mano (aprender de lo que predice, vidas de varios millones). Angri pasó entera a Rust (misma vida bit a bit, ~60× más rápido) y Python se borró.
- **Revisión del diseño** (docs/revision-diseno.md): paso 0 hecho (métricas nuevas en comparar: peor ventana de 10k, racha de hambre, hambre despierta/dormida y por estación, necesidad cruda < 0,15, malestar en el tope). Base: mano 40 % / propia 62 % del tiempo con alguna necesidad cruda < 0,15; el malestar nunca toca el tope. Paso 1 (trampas de la mente): a) foco ciego arreglado (`FOCO_CIEGO = 'neutro_todo'`, mano: cruda<0,15 −4 puntos, hambre −3, z ~−3; la propia no cambia). b) acotar la temperatura por malestar empeora todo (sacarla: cruda +45 puntos; es lo que la destraba): apagado. c) desmayo como final de episodio: mano −2 puntos de cruda (no claro), propia +2,7 (z 3,3): apagado. Paso 1 terminado. Paso 2 (el cuerpo y lo que siente): a) el crítico de la mano ve el cuerpo entero sin foco (`CRITICO_CUERPO = 2`): cruda<0,15 −5,4 puntos, hambre −7, trabadas 15 → 7 % (z ~−5, 512 pares); con la propia empeora y se ignora. b) el estrés ya no pesa en el malestar (`ESTRES_COBRA = 'sin_peso'`): cruda<0,15 −4 puntos en las dos mentes (z −5 / −6,5, 512 pares), algo más de heridas/mordidas. Paso 2 terminado (el tálamo de 5 necesidades queda anotado: está apagado); sigue el paso 3 (el mundo). Paso 3: a) invierno repartido (`INVIERNO`): neutro en las dos mentes (el hambre de invierno no es mayor que la de verano), apagado. b) vado en la crecida (`CRECIDA`): neutro (la crecida es rara), apagado. c) el agua enfría (`AGUA_FRIA`): se planta menos pero pasa más frío sin comer mejor, apagado. d) la cueva abriga y descansa (`CUEVA`): mano neutra, propia peor, apagado. e) quitar el regalo del desmayo (`DESMAYO_RESTO = 0,1`): arma el bucle de sufrimiento (racha de hambre ×8–11, desmayos ×2), queda 0,35. Paso 3 terminado sin nada prendido: lo que traba es la mente, no el mundo; sigue el paso 4 (atajos hechos a mano). Paso 4: regalos de la mano medidos (`alivia()` ~15 puntos de crudas, "veo comida" en el crítico ~15, "voy hacia la comida" ~2,5; los lugares nada: sacados, `ATAJO_LUGARES=False`). Propia: un solo crítico empeora, huellas largas (λ 0,9, γ 0,97) empeoran, **distancia fina con "me acerco / me alejo" mejora 14 puntos** (`DISTANCIA_PROPIA='fina'`, prendido). **Revisión terminada**: mano 25,7 % hambre / propia 42,0 % (paso 0: 38,6 / 58,2), trabadas 6 / 15 % (paso 0: 17 / 40), malestar nunca en el tope.
- **Qué sigue después de la revisión** (en este orden): **Aprender las recetas, paso 1 (2026-11-25): átomos "me acerco a X con foco n" (`ACERCO_FOCO`) no sirven** ('foco' neutro, 'foco_cerca' peor, 256 pares × 2 semillas; sacado, ver README). **Paso 2 (2026-11-25): las unidades de movimiento predicen cómo cambia el cuerpo y eso empuja al actor hacia el equilibrio (`PREDICE_ACTOR = 16`, prendido): propia hambre −3 a −5 puntos, crudas −3 a −4, heridas casi a la mitad, malestar −0,02 (z −2,5 / −3,9), 256 pares × 2 semillas; 64 come de menos.** 1) que la propia aprenda sola lo que falta de las dos recetas grandes: "qué alivia qué" (hecho en parte con el paso 2; la propia queda en ~37–38 % de hambre contra 25,7 % de la mano) y "hay salida a la vista" (**paso 3 (2026-11-25): que la tabla del crítico de la propia use el cuerpo entero como la mano (`CRITICO_CUERPO_PROPIO`) no sirve**: G=2 neutro, G=3 y cuerpo+foco empeoran, 256 pares × 2 semillas; apagado, ver README. Lo que le falta no es cómo ve el cuerpo sino ver la salida); medir contra la vara (~16 puntos de crudas): **cierre (2026-11-25): la distancia bajó de 16,5 a 14,0 / 12,7 puntos de crudas (hambre propia 39,4 / 37,7 % contra 25,7 / 25,9 de la mano, desmayos 52 → 44 / 41), 512 pares × 2 semillas; queda sobre todo "hay salida a la vista"**. **Paso 4 (2026-11-26): "hay salida a la vista" aprendida (`SALIDA_PROPIA = 3`, prendido): el mejor alivio que predicen las unidades de movimiento, relativo a lo lejos del equilibrio, en 3 franjas en la clave de la tabla V de la propia: hambre −4,2 / −2,1 puntos, crudas −2,7 / −1,7, desmayos −8 / −2, 256 pares × 2 semillas (medido en el i5); el cierre mano contra propia de arriba es de antes de este paso.** **Paso 5 (2026-11-26): que las unidades predigan también la sed y las demás necesidades (`PREDICE_TODAS`) no sirve**: % sed y % hambre neutros (bebe la mitad de veces con sorbos más largos), 256 pares × 2 semillas en el i5; apagado. **Paso 6 (2026-11-26): `SALIDA_LEJOS` (la salida a varios pasos, aprendida con TD) no sirve: heridas +40 % (z 8–9) y hambre +2,7 / 0,0, 256 pares × 2 semillas en el i5; apagado.** **Cierre 2 (2026-11-26, medido en GitHub Actions, `medir.yml`): con todo lo prendido la propia queda en 35,5 / 35,9 % de hambre contra 25,7 / 25,9 de la mano; distancia en crudas 16,5 → 14,0 / 12,7 → 11,0 / 11,2 puntos (ganó sola ~5,5 de los ~16 de la vara), trabadas 8,8 / 9,4 % contra 6,3 / 5,5, malestar nunca en el tope, 512 pares × 2 semillas.** 2) **Vidas largas (hecho, 2026-11-26): la propia alcanza a la mano en el año 3 y la pasa desde el 4; a los 50 años malestar 0,27 contra 0,41 (z −10), hambre 19,7 % contra 52,2 %, trabadas 11 % contra 45 %; la mano empeora toda la vida. Costo: heridas +57 %. 128 pares × 5 M en Actions.** 3) **(siguiente)** Sacar de la mano `alivia()` y el bit "veo comida" y volver a la etapa 14/15. Cómo se midió/relanzar las vidas largas: Actions run 45901483641: run 45901483641 (`comparar 5000000 128 "MUNDO=bosque OBJETOS=True" "... RASGOS=propios" --desde 60000`, 20 partes). Ver: `gh run watch 45901483641 --repo JAJADJSJAJ/Angri --exit-status`; bajar la tabla: `gh run download 45901483641 --repo JAJADJSJAJ/Angri -n tabla`; relanzar: `gh run rerun 45901483641 --repo JAJADJSJAJ/Angri --failed` (o un `workflow_dispatch` nuevo de `medir.yml` con esos argumentos). En el i5 quedó `~/medir/Angri/rust/largas2.sh` (mismo comando, -j 4, salida `largas2.txt`; ~1 día) por si se mide ahí. Vidas largas (1–5 M de ticks) mano contra propia con todo esto, para ver si la propia ya pasa a la mano antes del año 16. 3) Recién ahí sacar de la mano `alivia()` y el bit "veo comida" y volver a la etapa 14/15.
- **Sacar los atajos de la mano (2026-11-26, ver README):** sin `alivia()` ni "veo comida" la mano pasa de 24 a 45 % de hambre. Por qué empeora con los años: pesos del actor sin freno. `DECAE_ACTOR=1e-5` la deja plana 50 años (malestar 0,40, trabadas 68 → 4 %) pero heridas ×3,6; `ACTOR_POR_ACTIVOS` peor. Ambos apagados. **Freno por uso (`DECAE_ACTOR_MODO='presentes'`, 1e-4):** el freno viejo achicaba todos los pesos cada tick y borraba lo aprendido de los peligros raros; olvidando por uso, en vidas largas malestar plano 0,36 en 50 años, trabadas 68 → 0 %, hambre 68 → 34 %, pero heridas y mordidas ×2. **Prendido** (2026-11-26) tras medirlo con los atajos: vidas largas malestar 0,414 → 0,269 (la mano alcanza a la propia), trabadas 45 → 0 %, malestar alto 55 → 18 %, heridas/mordidas ×2. `'elegida'`, `DECAE_SOLO_POSITIVOS` y `DECAE_PROPIO` probados y apagados. Heridas: son exposición (por tick expuesta no suben); mordidas por cercanía ×2. `CRITICO_VECINOS`, `RASGO_ALREDEDOR` y `RASGO_MOVIL` (mordidas −20 % pero neto peor) probados y apagados. **Sin recetas la propia le gana a la mano (vidas largas 0,268 contra 0,359) y empata con la mano con recetas: **hecho (2026-11-26): `RASGOS='propios'` por defecto** (en la grilla empata en malestar, con más hambre y heridas). Sigue: sus 11 % de vidas trabadas en el bosque y las mordidas cerca del predador.** **Trabadas (2026-11-27): causa, el reparto de V entre tabla y unidades deriva (unidades +227 en las trabadas). `ANCLA_V` (0,001: trabadas 11 → 5 % pero no se confirma con otras semillas, z −1, y deja V desbocado en alguna vida) y `OLVIDAR_ULTIMO` (neutro) probados y apagados. `TOPE_V_PROPIO` tampoco: la deriva de V es síntoma de unas pocas. Causa real: bolsillo cuya única salida es una espina, y el miedo a PELIGRO no se ablanda con el malestar ni se pone a prueba. `PELIGRO_DESESPERA=0,5` baja heridas −35 % (z −11) pero no destraba ni mejora malestar (no se confirma): apagado. `DUDA_PROPIA` (sola o con DESESPERA) tampoco: más heridas sin destrabar. Apagada.** **Diagnóstico del bolsillo (`dg bols`): en las trabadas la espina de la puerta nunca se corre, y pasan solo ~1/3 del tiempo en el bolsillo; el resto, con hambre afuera. `VALE_LA_PENA=1` las saca del bolsillo (41 → 8 % del tiempo) pero no destraba (10,9 → 9,4 %, z −0,4) y empeora a las sanas: apagada. Sigue: qué traba fuera del bolsillo.** **Fuera del bolsillo (2026-11-27): 4 de 9 trabadas quedan congeladas en campo abierto con p(quedarse)=1; causa: el error TD de la propia explota (−41.607) temprano y clava al actor. `TOPE_DELTA_PROPIO = 17` (tope al error TD) **prendido**: 0 vidas desbocadas, las congeladas vuelven a comer, malestar −0,010 a −0,015, trabadas 10,9 → 7,8 / 7,0 → 3,9 % (dos tandas de 128 pares), heridas +4 %. Bolsillo (2026-11-27): entra pisando la espina; adentro el paso a la espina va sin temperatura del malestar y `PREDICE_ACTOR` le pone −3 a −9 (integridad baja pesa más). `TOPE_ACTOR=2` libera muchas de bolsillo pero traba otras en campo abierto (achica también el alivio): neto 0, heridas +24 %, apagada. `TOPE_COSTO=2` (tope solo al costo predicho) las saca antes del bolsillo sin trabar otras, pero las trabadas no bajan (7,8 → 7,0 / 3,9 → 4,7 %) y heridas +22–38 %: apagada. Vida por vida: libera 8 trabadas pero traba 8 sanas en campo abierto (quietas, eligen chocar): con hambre todo movimiento predice costo y el tope los iguala a todos. De las 15 trabadas base, 13 están encerradas (11 en bolsillo ≤3, 2 en encierros de 4–15 que `dg bols` no ve); solo 2 en campo abierto. `TEMP_COSTO` (costo predicho de la espina con la temperatura del malestar) saca del encierro (6,5 → 3,9 / 3,2 → 0,8 %) pero libera 9 y traba 10 sanas en la misma traba de chocar en campo abierto; heridas +35–48 %: apagada. Traba de chocar (diagnóstico): la arman los pesos w de las unidades de movimiento de la propia (60017: +10,9 de 11), que le acreditan al movimiento intentado contra roca o borde lo que fue quedarse; 93–99 % en el borde del mapa. Refutados: crítico apagado, δ chico, subtipos, evento previo. Bug: q de energía se desborda con TOPE_COSTO y da NaN en 2 vidas base (90036, 90126). `CHOQUE_ES_QUEDARSE` (2026-11-28): desastre, trabadas 8 → 87 %: si chocar nunca es la elegida, el gradiente del actor la sube cada vez que le va mal. Apagada; confirma que la traba vive en el crédito a los movimientos bloqueados. `CHOQUE_COMPARTE` (elegida + quedarse, dos términos) peor: trabadas 100 %; chocar recibe δ·(1−2p) y con p>0,5 vuelve a subir cuando le va mal. Apagada. `CHOQUE_EVENTO` (gradiente del evento "no se movió", estable): neutra (trabadas 7,8 → 6,3 / 3,9 → 5,5 %, malestar igual; libera 4, traba 4). Apagada: la ventaja de chocar no venía solo del crédito del choque. Bug del NaN (2026-11-28): en 90126 era la métrica (`mm` de lista vacía); en 90036 la predicción del cuerpo de la propia divide el TD por las activas de este tick pero lo aplica a toda la huella: ir y venir entre estado denso y ralo da ganancia >1, q crece hasta inf/NaN y congela al actor. `PRED_POR_HUELLA` (dividir por la suma de ev de la huella) lo arregla: 90036 pasa de 38 a 19.931 comidas, ningún NaN, pero en conjunto neutra (trabadas 7,8 → 8,6 / 3,9 → 3,9 %, malestar +0,005 / −0,002; libera 2, traba 3): apagada por la regla. Métrica arreglada (sin unidades activas promedia todas las de movimiento). `CRITICO_POR_HUELLA` (la misma división en el crítico propio): sola neutra (trabadas 7,8 → 9,4 / 3,9 → 4,7 %, malestar +0,008 / +0,001; también libera 90036); junto con `PRED_POR_HUELLA` neutra (7,8 → 6,3 / 3,9 → 4,7 %, malestar −0,002 / −0,001; libera 6, traba 5). Ambas apagadas por la medición, pero **prendidas** (2026-11-28) a pedido: arreglan un error de cuentas real (90036 deja de congelarse) y no empeoran. **Ventaja de chocar (2026-11-28): una brújula fija.** Las unidades del estado de la propia (cuerpo, celda, clima), prendidas casi siempre, tenían un peso por dirección absoluta: sumadas empujan siempre al mismo lado, eso lleva al borde, ahí chocar da δ ≈ 0 y nadie corrige el sesgo. Refutados: freno por uso (DECAE_ACTOR no hace nada con RASGOS='propios'), PREDICE_ACTOR (300× más chico), aliasing de las unidades de movimiento. `ESTADO_SIN_RUMBO` (un solo peso para los 4 movimientos en las unidades del estado) **prendida**: malestar −0,019 / −0,015 (z −2,6 / −2,3), trabadas 6,3 → 1,6 / 4,7 → 0,8 %, hambre −6,6 / −5,6 puntos, heridas −40 % (z −16 / −15), mordidas −12 %; libera 11, no traba ninguna. Quedan 3 trabadas (60035, 60057, 90082), las tres en bolsillo o encierro (1, 6 y 3 celdas) con espina de salida: el costo predicho de la espina (−4 a −13, a temperatura 0,3) contra quedarse/chocar que no predicen costo (mira un solo paso), y el gusto de integridad 2·(1−I) sube con el hambre. `GUSTO_TOPE=0,3` (tope a la distancia al equilibrio en el gusto): libera 60035 y 90082, no traba ninguna, pero en conjunto neutra (malestar +0,000 / +0,003, hambre −0,2 / +0,8): apagada. `COSTO_VENTANA=20` (las de movimiento aprenden el cambio del cuerpo acumulado mientras repite quedarse/chocar): no libera ninguna de las 3, neutra (malestar −0,001 / +0,002): apagada. Por qué no alcanza (2026-11-29): rachas de 1,35 pasos (alterna quedarse y choques), las unidades del estado ya se llevan el goteo, y sobre todo la espina se elige a temperatura 0,3 (p ≈ 6e-12) y nunca se vuelve a probar. `TEMP_COSTO` re-medida sobre la base nueva: libera las 3, traba 1 (60046), sin traba de chocar, pero heridas +26 % (z +10/+11) y malestar igual (−0,002): apagada. Ojo: `% trabadas` puede subcontar encierros; leerla con `dg % encierro espina`. `TEMP_COSTO_HAMBRE=0,2` (lo mismo, solo con energía < 0,2): libera las 3, traba 0, trabadas 0 % en las dos tandas, heridas +9 / +6 % (z +4,4 / +3,5), malestar −0,003 / 0,000: neutra, pero **prendida** a pedido (con `TEMP_COSTO=True`): 0 trabadas. Las 3 que quedan (1 %) son el límite actual.** **Mordidas y refugio (2026-11-29):** `MOVIL_PROPIA` (átomos "me acerco / me alejo de algo que se movió": la propia ve al predador igual que a una espina) es neutra en 256 × 200 k (mordidas/1k pred<=2 67,9 → 66,8): apagada; en 5 M (2 tandas de 128) también neutra (74,1 / 68,2 contra 73,4 / 68,8). El refugio propio de la etapa 14 era el borde del mapa: con métrica nueva `% duerme refugio armado`, el refugio armado de verdad no aparece (techo 0,01 %). `PREDADOR_DESPUES` (mordidas ×2: endurece el mundo) y `ACOSTARSE` (malestar peor, sueño cortado) medidas y apagadas. `SUENO_CUENTA=10` (lo vivido durmiendo se repasa con el paso con que se durmió): refugio armado +55 % (z 3,2) pero 0,15 % de las noches y malestar igual: apagada; en 5 M (2 × 128) neutra, las tandas se contradicen. **Diagnóstico de mordidas (`dg mord`):** despierta, lo sintió y tenía escape en ~95–100 % de las mordidas, y en la mitad se quedó quieta; con el predador al lado (~200 ticks por millón) p(quedarse) 0,39 y no baja con los años. `QUEDO_CERCA` empeora; `MOVIL_PROPIA` con "me quedo cerca de algo que se mueve" igual: apagadas. El límite es la poca experiencia. `REPASO_DOLOR` (repasar más las mordidas) no cambia nada: el repaso no tiene huella y el crítico no ve al predador, así que el dolor no llega al paso de quedarse. `CRITICO_VECINDARIO` (el crítico ve lo que hay alrededor) tampoco: p(quedarse) igual y malestar peor, apagada. Siete llaves sin bajar las mordidas: el límite es la poca experiencia. Más encuentros (`PREDADOR_HARTO` 500/200, `OLOR_PREDADOR=8`): +40 % de práctica y p(alejarse) igual, no sube con los años; el mundo no se cambia. **La mano no esquiva mejor:** recibe tantas mordidas por vida (63–68 contra 60) y se aleja menos al lado (0,37–0,42 contra 0,45); su `mordidas/1k pred<=2` bajo era porque pasa 2,5–4 veces más tiempo cerca. Ninguna mente aprende a alejarse ya pegada al predador; la propia lo evita manteniendo distancia. **Refugio (2026-11-30):** la cadena del techo se corta en los dos soportes (0,28 pares en el mundo); `VIGA_CORTA` (un soporte) techa ×2,4 pero duerme bajo techo 0,012 % y el malestar no mejora: apagada. `dg techo`: arma el techo donde hay objetos y no vuelve (a ~30 celdas al dormirse; con lluvia bajo techo 0 %, frío +13 puntos). `ATAJO_LUGARES` no podía andar (`UMBRAL_RECUERDO=1e9`). `LUGAR_LENTO` (memoria de alivios lentos) aprende el agua (sed −1,2) pero no vuelve al techo: apagada. Mundo: objetos ×3 arma y usa refugios ×6 (0,68 % de las noches) pero por encontrárselos, no por buscarlos; lluvia más fría solo da más frío. No se cambia el mundo. `TECHO_RECUERDO` (rumbo "hacia el último techo donde estuve"): primera llave que la hace volver (bajo techo ×1,9, z 2,8) pero 0,02 % de las noches, frío igual y algo más de sed: apagada; con lluvia el doble de fría (y con objetos ×3) tampoco la manda al techo. `REPASO_ATRAS` (el sueño repasa el día al revés): malestar −0,003 a −0,006, hambre y sed −0,5 a −1 punto, heridas +7–11 %, en 4 tandas; no se confirma con otra semilla (z −1,2), apagada; en vidas largas (128 × 5 M) ayuda los primeros años y empeora de grande (malestar +0,003, heridas +7 %): confirmado, apagada. No cambia el techo. `TECHO_CERCANO` (rumbo al techo recordado más cercano): vuelve más (objetos ×3: bajo techo +70 %, z 3) pero el viaje le cuesta comida, malestar +0,003 (z 2,4): apagada. `HOGAR` (rumbo a su zona, para que techar donde vive): no techa ahí, duerme menos bajo techo y pasa más sed (+1 a +2,5): apagada. Lo abierto: que busque el refugio cuando lo necesita. **Antes:** un freno que no borre el cuidado (decaer solo los rasgos-sesgo 50–56 y 40+n, o meter los rasgos de la mano en la renovación de la propia con `RASGOS='ambos'`), registro de pesos/entropía por año, recompensa centrada (`r − r̄`). Si la mano sin atajos no alcanza a la propia, se descarta.
- **Medir en GitHub Actions** (2026-11-26): `rust/medir-actions.sh` o `gh workflow run medir.yml` reparte `angri comparar` en hasta 20 runners y junta con `angri juntar` (misma tabla que una sola corrida). Es la forma preferida de medir; el i5 queda de respaldo.
- En el i5 quedó **apagada a propósito** (`systemctl disable --now angri`): no vive ni evoluciona hasta que Angri esté completa. Ya tiene la versión en Rust instalada (`/opt/angri/angri`), sin nacer; la de Python (81.862.072 ticks) quedó en `/var/lib/angri/python-viejo/`. `instalar.sh` no la prende sola; para prenderla: `sudo systemctl enable --now angri angri-visor`.

- **Presentación (2026-12-05):** README con resumen y capturas arriba (`docs/img/`), borrador para LinkedIn en `docs/linkedin.md`.

### Orden
1. ~~**13b. Objetos con física, sin recetas.**~~ (hecha) Propiedades (largo, peso, dureza, flota, arde, flexible) y acciones (agarrar, soltar, apilar, atar, golpear, frotar). El mundo no sabe qué es una casa: techo tapa lluvia, paredes cortan viento, hueco chico frena al predador. Refugio y puerta emergen si se le ocurren. (La guía: una actividad propia que la devuelva al equilibrio, crear, es una válvula de regulación sana.) Va antes que la 14 porque le da a la mente algo que los rasgos hechos a mano no pueden ver: así la 14 se mide contra un problema real.
2. **14. Mente que arma sus propios rasgos.** Con sentidos ricos y objetos la lista hecha a mano no alcanza. Más parámetros (miles a cientos de miles; con Rust entran), tocando solo los activos. Prevenir la pérdida de plasticidad (Dohare 2024): reiniciar de a poco lo inútil.
3. ~~**El mapa de Fran: avatar en el visor.**~~ (hecho 2026-11-30: `angri vivir --fran --ritmo 20` + `angri visor`; moverse, dejar fruta, decir frases de 2 palabras que Angri oye a ≤ 6 pasos. Angri ve a Fran desde el 2026-12-05, como al mayor de la etapa 15.) Refugio cerrado por ahora: TECHO_RECUERDO, lluvia más fría, REPASO_ATRAS, TECHO_CERCANO y HOGAR medidas y apagadas; sabe volver al techo con un rumbo pero no le conviene. Moverse por el mapa, darle comida, decirle palabras: el maestro pasa a ser una persona, sin modelos externos (en `visor.rs`/`visor.html` y un canal de entrada a `angri vivir`).
4. **15. Imitación** de un "mayor" que a veces hace algo útil. (Empezada 2026-11-30: `MAYOR`, un mayor que va hacia la comida que huele, con átomos "me acerco al mayor" y "voy para donde fue": neutra en 2 × 256 pares, apagada. `MAYOR_CERCA=6` + `MAYOR_OLFATO=12` (anda cerca, ella lo oye, huele comida al doble): **aprende a seguirlo, hambre 19,2 → 14,7 % (z −11), malestar −0,010 (z −5), heridas +11–16 %**, 2 × 256 pares; apagada hasta decidir si el mayor queda fijo en el mundo. `MAYOR_TECHO=15` (con lluvia o de noche la lleva al techo o la cueva): la sigue a la cueva (×2–3) pero casi no hay techos cerca y la cueva no abriga más; hambre +1,3 / +2,2 puntos: apagada. `MAYOR_HUYE=4` (el mayor se aleja del predador): neutra (mordidas 11,2 / 10,1 contra 11,0 / 10,7; al morderla sigue sin alejarse), apagada. `MAYOR_HASTA=300000` (crece con él y después vive sola, 2 × 256 × 500k): **depende de él**: ya sola tiene +1,5 / +1,8 puntos de hambre (z 3) contra la que nunca lo tuvo; aprendió a seguirlo, no a buscar. `MAYOR_RETIRA` (la ayuda baja de a poco hasta irse): ya sola igual de mal (+1,2 / +1,8, z 2,4 / 2,8), apagada. Diagnóstico `dg mayor` (2026-12-01): al irse, 504 unidades (12 %) y 16,7 % del |w| del banco son del mayor; 200.000 ticks después quedan 183 (11,9 % del |w|), muertas pero sin reciclar. No votan, así que el daño parece estar en lo que no aprendió (crédito de la comida a "seguí al mayor"). `MAYOR_RECICLA` (reiniciarlas al irse): ya sola igual de mal (+1,7 / +1,6), apagada: no es el lugar. **Los átomos de comida pesan 17 % menos al irse (z −7,5) y 8 % menos al final: bloqueo (Kamin) — el mayor se lleva el crédito de la comida.** `CREDITO_PROPIO` (cada unidad de movimiento aprende como si eligiera sola): sin mayor malestar −0,005 pero heridas +31 % (z ~10); con el mayor que se va achica el bloqueo a la mitad pero ya sola sigue peor (+2,3): apagada. Crítico (`dg sorpresa al comer`): la comida sorprende igual con el mayor (0,205 contra 0,195): el bloqueo es solo del actor. **Etapa 15 cerrada (2026-12-01): el mayor ayuda mientras está, pero no enseña; todo apagado.**) Aprender de otros sin palabras; cubre la "necesidad de contacto" de la guía.
5. ~~**16. Chat con Fran como maestro**~~ (cerrada 2026-12-03: entiende a Fran y le habla; el paso 3, aprender del alivio después de pedir, ya estaba medido en la etapa 9 y no sirve. Empezada 2026-12-01: paso 1 hecho, el visor como chat: botones con las palabras, "lo que entiende", el maestro automático se calla con `--fran` y las frases de Fran ya le enseñan. **Paso 2 hecho (2026-12-03):** con `--fran` Angri tiene boca (la `Habla` de la etapa 8): asocia lo que siente con las palabras que le oye a Fran y las dice cuando vuelve a sentir eso; el visor muestra lo que dice. Sigue: que Fran le hable en vivo y ver si aprende a pedir bien; quizás que la respuesta de Fran (el alivio) también le enseñe a la boca. Con `--maestro` el maestro automático sigue hablando de fondo y Fran se mete cuando quiere.) (sin LLM: regla del proyecto). **Frases de dos palabras y preguntas (2026-12-04):** con `--fran` dice cosa + dirección ("comida norte") con su propio diccionario, y contesta "preguntarle qué le pasa" (P). **Palabras nuevas (2026-12-05):** Fran las inventa en el visor y ella las asocia con lo que siente (7 necesidades + base); "frío" se pega al calor en 2 de 2 vidas. **Con lo que percibe (2026-12-05):** también los átomos de su mente (169 rasgos); "frío" dicho con frío 61–91 % contra 28–39 % de base, pegado al átomo "calor bajo". Sigue: probar "lobo" (no se cruzó con ninguno; para ella lobo = espinas = peligro).
6. **17. Mundo más grande** (hecho 2026-12-03, opcional: `BOSQUE_ANCHO=256 BOSQUE_ALTO=256`): todo escala con el área, un predador y un río cada 64×64 (mosaico). 256 pares × 1 M: malestar 0,242 → 0,259, hambre 10,5 → 16,3 %, sed 11,0 → 12,6 %, mordidas 50 → 81; la diferencia se achica con los años. **Por defecto desde el 2026-12-03** (las pruebas siguen en 64×64; la vida del i5 nace en el bosque grande con objetos; para comparar con lo viejo, `BOSQUE_ANCHO=64 BOSQUE_ALTO=64`); otros animales (presas, competidores) quedan para después.
7. **Mucho después: leer** (Wikipedia), cuando tenga cientos de palabras ancladas en lo vivido.
8. **18. PC como cuerpo** (empezada 2026-12-03; sin la temperatura real del i5, que calienta solo y daría malestar sin salida). Paso 1 hecho y prendido: `PENSAR_CANSA=0.5`, pensar da sueño (la adenosina sube según las unidades activas): malestar −0,008 / −0,006 (z −4,3 / −3,1), mordidas −8 a −11 %, se duerme ~6 % menos veces; no aprende a pensar menos. Diagnóstico hecho: la vigilia pasó de reloj fijo (cv 0,09) a depender de lo pensado (cv 0,46, corr largo–activas −0,36); cuenta todo el tramo, no un pico final. Paso 2: `PENSAR_GASTA=0.5` (pensar gasta energía) neutro (malestar −0,002, z −1,2), apagado. Paso 3: `REPASO_PENSADO=0.5` (el sueño repasa según lo pensado) neutro (malestar −0,002, z −1,0), apagado. Etapa 18 cerrada. Para el i5: hecho, `CPUQuota=40%` en `deploy/angri.service` (se aplica al reinstalar).

9. ~~**19. Que imagine antes de actuar**~~ (cerrada 2026-12-06, todo apagado; ver "Dónde está hoy"; empezada 2026-12-03). Diagnóstico hecho: lo que predicen las unidades es cuánto cambia cada necesidad en ~10 pasos, no el mundo; saber la acción ayuda a predecir comer (R² 0,60 → 0,81) pero no lastimarse (0,63 → 0,58). Paso a hecho (`MODELO_MUNDO=2`, solo mide): predice el estado siguiente con 3 veces menos errores que "sigue igual" (acierta 73 % de los cambios). Paso b (`IMAGINA=1`, imaginar un paso y valorarlo con el crítico) neutro (malestar −0,002, mordidas igual), apagado: imagina solo su cuerpo y su celda, y el crítico no ve alrededor. Paso c (`IMAGINA_ALREDEDOR`, el modelo predice también lo de alrededor y valora dos pasos) neutro a peor (heridas +7 %, z 4,5), apagado, ~10× más lento: lo de alrededor apenas le gana a "sigue igual", porque cada unidad aprende por separado cómo se corre el paisaje al moverse. Paso d (`IMAGINA_CORRE`, 2026-12-06): el corrimiento se aprende una sola vez para todo el paisaje (acierta los 5 movimientos, 99,6 %), pero imaginar con él es peor (heridas +10 %, z 6; por tick expuesta +27 %, z 8; hambre +1,2, z 2,4; 256 pares × 1M), apagado: el paisaje imaginado ya es bueno, falla quien lo juzga (lo imaginado no trae lo que toca y el crítico/las unidades empujan sobre las espinas hacia la comida). Paso e (`IMAGINA_CONFIA`, 2026-12-06): la confianza en lo imaginado se aprende sola (regresión de δ sobre lo imaginado, llega a ~0,12): neutra (malestar, hambre, heridas igual; 256 × 1M), apagada. Imaginar un paso no le dice nada que sus unidades de movimiento no supieran. Paso f (`IMAGINA_PASOS=4`, 2026-12-06): imaginar 4 pasos (después del primero, lo que ella haría allá) contra 1, 2 × 256 × 1M: mordidas −2,0 (z ~−2,7 juntas), hambre −0,5 y malestar −0,0015 (z ~−1,2/−1,5, no claros), heridas +1 %, ~4× más lento: apagada. Lo más prometedor de la etapa (baja las mordidas). Abierto: imaginar lo que no ve (dónde estaba la comida que ya no ve), o más pasos/más barato. Plan original: a) un modelo del mundo aprendido: predecir qué va a sentir (átomos) después de cada movimiento; b) usarlo para imaginar 2–3 pasos y sumar lo imaginado a la elección; c) más lejos. Apunta a los defectos de fondo: huir del predador ya encima, volver al refugio, buscar comida sin depender de la suerte.

