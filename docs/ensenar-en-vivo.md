# Enseñarle palabras a Angri en vivo

Angri ya aprende sola unas 41 de sus 60 palabras con el nombrador automático. Las que no aprende sola son las que
casi nunca le pasan, o que se sienten parecido a otras. Esas son las que le podés enseñar vos.

## Cómo arrancar

En PowerShell, desde la carpeta `rust` del repo:

```powershell
.\ensenar.ps1
```

- **La primera vez** nace en el bosque y vive sola 1.000.000 de ticks (unos 10 años suyos, alrededor de un minuto).
  Así ya sabe moverse y comer cuando la conocés.
- Después se abre el visor en el navegador (`http://127.0.0.1:8080`) y vive a 20 ticks por segundo con vos
  adentro (sos el muñeco azul).
- **Para terminar:** Ctrl+C en la ventana donde vive Angri. Guarda sola. La próxima vez sigue donde quedó (en
  `rust\datos-ensenar`).
- Si querés que vaya más rápido o más lento: `.\ensenar.ps1 -Ritmo 40`.

## Qué hacer

1. **Acercate**: te oye a 6 casillas o menos, y solo despierta. Flechas o WASD para moverte, o clic en el mapa.
2. **Nombrá lo que está pasando ahora**, con los botones de sus 60 palabras (panel "Vos (Fran)"). Ella asocia la
   palabra con lo que siente en ese momento: decila solo cuando es verdad.
3. **Corregila**: cuando dice algo (globo rosa, por ejemplo «agua norte»), tocá **sí, es eso (Y)** si es verdad
   o **no (N)** si no.
4. **Preguntale qué le pasa** (P) cada tanto, para ver qué aprendió.
5. **Inventá palabras nuevas** en el cuadro "Inventá una palabra" (hasta 16; solo letras). Funcionan igual: decila
   siempre en la misma situación.

Lo que más sirve es la constancia: misma palabra, misma situación, muchas veces.

## Qué palabras enseñar primero

Estas son las que sola no aprende (cuántas de 64 vidas las aprendieron sin vos):

| palabra | sola | cuándo decirla |
|---|---|---|
| **frío** | 2 | de noche o con lluvia, afuera |
| **llena** | 1 | justo después de que comió bastante |
| **cansada** | 9 | cuando está por dormirse |
| **tarde** / **mañana** | 0 / 14 | a la tarde, después del mediodía / a la mañana temprano |
| **lobo** | 30 | cuando el lobo está a pocas casillas |
| **come** | 16 | en el momento en que come |
| **descansada** | 30 | cuando se despierta |
| **fuego**, **techo**, **muerde**, **lastima** | 0 | cuando pasan (son raras: aprovechá cada vez) |

En los botones van sin tilde ni eñe: frio, manana.

Las de lugares, direcciones, estaciones, agua o río ya las sabe: no hace falta enseñarlas.

## Cómo saber si aprendió

- En el visor, cada palabra inventada muestra con qué la asocia.
- Cuando le preguntás (P), si contesta con la palabra justa en la situación justa, la aprendió.
- Lo que dice en el globo: si al decir «frío» de verdad está con frío, ya la tiene.

Tu presencia no cambia su vida medida (lo que se mide con `comparar` es sin vos), y el i5 sigue apagado: esta
Angri vive en tu PC solo mientras está abierto `ensenar.ps1`.
