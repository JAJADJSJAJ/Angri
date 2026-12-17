# Textos para que Angri lea (etapa 42)

`wikipedia.txt`: unos 140 artículos de la Wikipedia en español sobre animales, clima y naturaleza (lobo, lluvia,
bosque, fruta, río, fuego, invierno, ...), bajados el 2026-12-17 con la API de Wikipedia como texto plano
(`action=query&prop=extracts&explaintext=1`). Cada artículo empieza con `== Título`.

El texto es de los autores de Wikipedia, con licencia [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/deed.es);
la historia y los autores de cada artículo están en `https://es.wikipedia.org/wiki/<Título>`. Acá se usa sin
cambios (solo se juntaron en un archivo).

`cuentos.txt` (etapa 45): cuentos y fábulas de dominio público, con escenas de animales y naturaleza, bajados el
2026-12-17:
- de [Wikisource en español](https://es.wikisource.org) (texto ya transcripto, de dominio público): Horacio
  Quiroga, *Cuentos de la selva* (1918) y *Anaconda* (1921); *Fábulas de Esopo, filósofo moral, y de otros famosos
  autores*; Tomás de Iriarte, *Fábulas literarias* (1782). Cada página empieza con `== Título`.
- de [Project Gutenberg](https://www.gutenberg.org/ebooks/13507) (#13507, dominio público en EE.UU.; Quiroga
  murió en 1937): Horacio Quiroga, *Cuentos de amor de locura y de muerte*, sin el encabezado ni la licencia de
  Gutenberg.
