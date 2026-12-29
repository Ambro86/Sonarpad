# Changelog

Version 0.9.39 – 2026-12-29

1. Si YouTube te pide que inicies sesión, hazlo en Firefox. Luego, en Opciones → Audio, marca «Usar cookies de Firefox para YouTube (experimental)». Así, yt-dlp puede usar las cookies del navegador para reproducir contenido, descargarlo y obtener transcripciones. La opción está desactivada de forma predeterminada. Sonarpad recuerda tu elección al reiniciarse.
2. Cuando se necesita yt-dlp para YouTube, Sonarpad usa automáticamente Deno o Node.js para las comprobaciones de JavaScript. Si no encuentra una versión compatible, descarga Deno y verifica su integridad.
3. Si el reproductor indica que la carga ha fallado, Sonarpad ya no espera 60 segundos antes de volver a intentarlo o mostrar el error. El tiempo de espera para los vídeos que tardan en cargar no cambia.

Version 0.9.38 – 2026-12-29

1. SonarTube ahora utiliza el catálogo integrado para explorar canales con direcciones @nombre, listas de reproducción y mixes de YouTube. Puedes ordenar los vídeos del canal por popularidad o fecha. Los elementos repetidos ya no ocupan espacio en las páginas siguientes.
2. Si intentas guardar un vídeo eliminado en DailyEmotion, Sonarpad te avisa antes de pedirte el formato y la carpeta de destino. Antes aparecía un error técnico durante la descarga.
3. Se ha corregido un error que podía impedir la importación de una transcripción de YouTube después de elegir el idioma.
4. SonarTube y SonarMusic permiten reproducir listas completas de forma continua. En SonarMusic también puedes reproducir álbumes enteros. Pulsa la tecla Aplicaciones y elige «Reproducir desde aquí» para empezar en una pista concreta. Ctrl+Av Pág y Ctrl+Re Pág cambian de pista. Esc detiene la reproducción y vuelve a la lista.
5. En SonarTube, «Ver comentarios» ahora abre los comentarios y las respuestas aunque el formato de vídeo no esté disponible. También encontrarás esta opción en el menú contextual de las canciones de SonarMusic.
6. En Ver → Fuente, los lectores de pantalla ahora pueden anunciar qué fuente está seleccionada al recorrer la lista con las flechas.
7. Al abrir una emisora de radio, el lector de pantalla anuncia el nombre de la emisora y, si está disponible, el título de la canción o del programa en emisión.

### Audiodescripciones con inteligencia artificial

Ahora puedes elegir Qwen 3.8 Omni Flash como alternativa a Gemini para crear audiodescripciones con Sonarpad AI. Puedes usar el mismo código personal y el saldo que ya tienes disponible.

El 1 de enero de 2027, Google duplicará las tarifas de Gemini 3.8 Flash. El coste de las audiodescripciones creadas con este modelo se ajustará automáticamente a partir de esa fecha.

Las tarifas de Qwen se mantendrán sin cambios, por lo que seguirá siendo una alternativa más económica.

**Qwen puede aplicar filtros de contenido más restrictivos que Gemini.** Recomendamos usar Gemini para películas con escenas sexualmente explícitas, violencia especialmente intensa u otros contenidos sensibles.

En nuestras pruebas, Qwen destacó en la audiodescripción de películas por su atención al detalle, la naturalidad del lenguaje y la precisión con la que describió cada escena en el momento oportuno. Tampoco mostró la tendencia a adelantar acontecimientos que tuvimos que corregir en Gemini.

El saldo que ya hayas adquirido conservará íntegramente su valor en euros.

Version 0.9.37 – 2026-12-13

1. Al guardar un archivo Markdown como HTML con «Guardar como», los encabezados, la negrita, la cursiva, las listas y los enlaces se convierten ahora en los elementos HTML correspondientes.
2. En DailyEmotion puedes elegir «Crear audiodescripción con IA» desde el menú Reproducción mientras se reproduce un vídeo, o desde el menú contextual de un vídeo en los resultados de búsqueda, en los vídeos recientes o en los favoritos. Desde ese menú contextual también puedes guardar el vídeo o transcribir su audio.
3. Corregidos y actualizados SonarTube y SonarMusic para restablecer la reproducción y la descarga de audio y vídeo.
4. En las opciones de Whisper puedes activar «Transcripción multilingüe» para detectar cambios de idioma en una misma grabación. Sonarpad recuerda tu elección.
5. En las opciones de Whisper puedes elegir el idioma de dictado. SonarPad recuerda tu elección al reiniciarse y la mantiene cuando transcribes un archivo de audio o vídeo en otro idioma.
6. Ahora puedes elegir una voz de Microsoft en las opciones y al crear audiodescripciones aunque falle la actualización del catálogo en línea. La síntesis de voz sigue requiriendo conexión a Internet.
7. Al crear una audiodescripción, puedes copiar un vídeo en el Explorador de archivos con Ctrl+C y pegarlo en el campo del vídeo con Ctrl+V. SonarPad completa automáticamente la ruta de destino y conserva la que hayas elegido.

Version 0.9.36 – 2026-12-03

1. Si el cambio de pista de audio de YouTube en SonarTube falla al primer intento, SonarPad vuelve a intentarlo automáticamente con un enlace alternativo a la misma pista. Esto facilita, por ejemplo, el cambio entre el audio original en inglés y la audiodescripción en inglés.
2. Desde el menú Archivo puedes dividir el documento abierto en archivos .txt numerados. Elige entre 2 y 10 partes o un número de caracteres por parte. Ambos modos admiten valores personalizados.
3. Con un archivo local de audio o vídeo abierto, usa el menú Reproducir para dividirlo en entre 2 y 10 partes o introducir otra cantidad. Al terminar, pulsa Aceptar para volver al archivo original.
4. Al crear una audiodescripción, SonarPad recuerda tus instrucciones opcionales para Gemini hasta que las cambies o las borres, incluso si cierras la ventana antes de empezar.
5. La búsqueda de viajes de SonarPad Mobile ya está disponible en Windows. Puedes buscar trenes, vuelos, autobuses y ferris, elegir el trayecto que prefieras y comprar el billete en Omio. SonarPad no recibe comisiones por las compras ni utiliza tus búsquedas para rastrearte.
6. Desde el menú Herramientas puedes buscar conciertos, sesiones de cine, eventos deportivos y otros espectáculos. Filtra por país, ciudad, categoría o fecha y abre un evento para consultar las entradas disponibles.
7. Con DailyEmotion puedes buscar vídeos y canales, reproducir los vídeos y guardarlos en tus favoritos, como en SonarTube. El nombre es un juego de palabras elegido por el autor.
8. Al unir vídeos MP4 compatibles, SonarPad conserva la calidad de vídeo original y solo recodifica el audio si lo requiere la tasa de bits elegida. También puedes unir archivos MP3 y WAV compatibles sin recodificarlos. Si la unión directa falla, SonarPad vuelve a intentarlo con recodificación.
9. Al convertir archivos puedes mantener la calidad de vídeo original o elegir 1080p, 720p, 480p o 360p para reducir el tamaño, incluso si mantienes el formato MP4.
10. Cine ahora reproduce tráileres de YouTube con pistas de audio y vídeo separadas. Si un tráiler no está disponible en tu país o no tiene un formato reproducible, SonarPad indica el motivo.

Version 0.9.35 – 2026-11-30

1. Se ha corregido un error que podía interrumpir casi al final la exportación de un audiolibro largo con voces SAPI a un único archivo MP3.
2. Los resultados de búsqueda de SonarTube ahora indican cuándo se publicó un vídeo, por ejemplo «hace 4 horas», si YouTube facilita ese dato. Junto al número de visualizaciones también puedes leer la duración en palabras, por ejemplo «5 minutos y 35 segundos».
3. En «Guardar como» puedes elegir HTML, PDF, Markdown o texto sin formato. La conversión de HTML a Markdown conserva los encabezados, enlaces, listas y énfasis. Ctrl+S guarda los cambios posteriores en el formato elegido.
4. Mientras ves un vídeo, pulsa F o elige «Reproducción → Vídeo a pantalla completa» para verlo a pantalla completa. Pulsa Esc para volver al tamaño anterior de la ventana sin interrumpir la reproducción. Esta opción de menú solo aparece si está activada la opción «Ver → Mostrar video durante la reproducción».
5. Al grabar un pódcast puedes editar el título propuesto antes del campo de ubicación de guardado. Puedes añadir una sintonía inicial, otra final y música de fondo que se repite mientras hablas. El volumen de la música empieza al 20 % y se puede ajustar. Para escucharla mientras grabas, marca la casilla de escucha, desactivada de forma predeterminada. Usa auriculares para que el micrófono no vuelva a captar la música. La escucha se pausa y se reanuda con la grabación.
6. Al crear una audiodescripción, puedes dar instrucciones opcionales a Gemini, como «Describe sobre todo la ropa» o «Fíjate en las miradas que intercambian los personajes». Para un evento deportivo, prueba «Céntrate en las jugadas». También puedes pedir un lenguaje más sencillo o un tono menos formal. Deja el campo vacío para crear la audiodescripción como hasta ahora.

Version 0.9.34 – 2026-11-25

1. En SonarTube, abre un canal y pulsa Intro en la primera opción, «Filtrar contenido», para elegir entre vídeos, listas de reproducción, Shorts, cursos y pódcasts. Puedes cambiar de sección aunque el canal no tenga una pestaña de vídeos.
2. Para la transcripción de audio ahora puedes elegir entre 73 idiomas, incluido el hebreo. Los nombres de los idiomas se muestran en el idioma de la interfaz.
3. Cada vez que inicias una transcripción, Sonarpad te pide que elijas el idioma del audio. Así puedes cambiar de idioma sin abrir las opciones.

Version 0.9.33 – 2026-11-24

1. Se ha corregido un error que mostraba caracteres ilegibles en algunos archivos .doc de Word. Ahora el texto y los números de las tablas se leen en el orden de las celdas.
2. Los cortes sencillos de audio ahora se guardan sin recodificar si se conserva el formato original compatible. Si la copia falla, Sonarpad vuelve a intentarlo automáticamente con recodificación. Para un corte preciso, marca la casilla de recodificación.
3. Si un error de cabecera impide preparar los segmentos de vídeo tanto con audio como sin él, Sonarpad vuelve a intentar la audiodescripción automáticamente con una copia MP4 temporal para el análisis. El archivo original se conserva intacto.
4. Se ha mejorado la actualización de la línea braille al empezar a escribir después de abrir Sonarpad. El editor comunica al lector de pantalla la posición del cursor desde el primer carácter tecleado.

Version 0.9.32 – 2026-11-19

1. Las fuentes RSS creadas con palabras clave se cargan de forma más fiable. Si la solicitud a Google Noticias tarda más de 4 segundos, Sonarpad prueba automáticamente otro método para obtener los artículos.
2. En SonarTube y SonarMusic, si un vídeo tiene varias pistas de audio, puedes cambiar de pista durante la reproducción desde el menú de reproducción.

Version 0.9.31 – 2026-11-19

1. Si Gemini bloquea un segmento al crear una audiodescripción, Sonarpad vuelve a intentarlo en fragmentos de un minuto. Si algún minuto sigue bloqueado, conserva el audio original de ese tramo y continúa con el resto del vídeo.

2. En los artículos RSS, al seleccionar turco se usa la edición turca de Google Noticias para los titulares, las categorías y las nuevas búsquedas por palabra clave. Se ha eliminado una solicitud duplicada al abrir las fuentes.

Version 0.9.30 – 2026-11-19

1. Favoritos: se ha añadido «Ordenar alfabéticamente» al menú contextual de SonarTube, SonarMusic y radio, también disponible directamente en las suscripciones a podcasts. Se guarda el orden y el lector de pantalla anuncia la finalización.

2. Cuando TMDB identifica una película o serie de animación, Sonarpad busca el título automáticamente en AniList. Las ilustraciones de los personajes ayudan a Gemini a reconocer quién aparece en escena. Si no hay una coincidencia fiable o faltan imágenes, la audiodescripción continúa como de costumbre.

3. Traducción completa de Sonarpad para Windows al turco, incluida la interfaz, las opciones, el calendario con 365 conmemoraciones y 128 citas, las audiodescripciones, los selectores de idioma, la ayuda, las donaciones y el historial de cambios.

4. Sonarpad ahora abre también los libros EPUB que usan mayúsculas y minúsculas distintas en la ruta interna de container.xml. Antes, al abrirlos, aparecía un error que indicaba que no se encontraba el archivo.

Version 0.9.29 – 2026-11-16

1. Audiodescripciones con reparto y fotos de TMDB: introduce el título de una película o serie y un año opcional; elige la producción, temporada y episodio. Gemini recibe nombres y fotos de actores como indicios, nunca como identidades confirmadas. Los catálogos guardan los enlaces de las fotos para reutilizarlas. Para los contenidos animados, la audiodescripción no puede utilizar este servicio, ya que proporciona fotos de los actores de doblaje, que no ayudarían a reconocer a los personajes de dibujos animados. La implementación de este sistema no garantiza un reconocimiento de los personajes del 100 %, ya que a veces TMDB no proporciona fotos de todos los personajes del reparto. Sin embargo, aumenta enormemente la fiabilidad del reconocimiento.

2. **¡Novedad: voces Gemini en todo Sonarpad!** Voces naturales y expresivas, cercanas a la voz humana, para crear audiolibros y audiodescripciones, leer noticias, libros y documentos y utilizar la síntesis de voz en las funciones del programa. Puedes elegir Sonarpad AI con tu código de acceso o tu clave API Gemini personal.

Version 0.9.28 – 2026-11-13

1. Editor: Ctrl+X y Editar > Cortar anuncian brevemente «Cortado» con NVDA o JAWS cuando se elimina realmente el texto seleccionado.

2. Búsqueda de radios: añadidos Rock alternativo, Bandas sonoras y Música de videojuegos. También se puede escribir cualquier género y se recuerda la elección.

3. Traducción de texto: eliminada la integración con DeepL que ya no funcionaba. Ahora se utiliza únicamente Google Translate, como en iPhone.

4. Sincronización en la nube: añadidos los favoritos de SonarMusic entre Windows, Mac y móvil, incluidas canciones, álbumes, artistas y listas. Las listas existentes se combinan y las eliminaciones explícitas se sincronizan.

5. Podcasts: los marcadores automáticos y la posición de escucha se sincronizan entre Windows, Mac y móvil, incluso al reproducir episodios desde la caché de Windows. Las posiciones antiguas no sustituyen a las más recientes; también se sincronizan el final de la reproducción y la eliminación de marcadores.

Version 0.9.27 – 2026-11-11

1. SonarTube y SonarMusic: corregido un bloqueo que impedía reanudar la reproducción después de una pausa prolongada. El audio y el vídeo continúan desde la posición guardada.

2. Buscar lugares y negocios: traducidos a todos los idiomas compatibles los botones «Nueva búsqueda» y «Abrir todo», que seguían apareciendo en italiano.

3. YouTube: ahora se muestra un mensaje claro cuando un vídeo requiere iniciar sesión, en lugar del error genérico «yt-dlp failed», evitando reintentos innecesarios.

4. Diccionario de pronunciación: añadida protección contra la pérdida de datos durante las actualizaciones y al guardar desde otras ventanas, junto con una copia de seguridad de los ajustes para recuperarlos si el archivo se daña.

5. Rutas: al pulsar Esc desde la ruta elegida se vuelve a las alternativas, conservando la selección anterior sin repetir la búsqueda.

Version 0.9.26 – 2026-11-07

1. Añadida la búsqueda de lugares y negocios en todos los idiomas, con resultados internacionales, descripciones, valoraciones, número de reseñas, horarios y sitios web cuando están disponibles. En la interfaz italiana sustituye a las Páginas Blancas y Amarillas, conservando sus resultados y las búsquedas por nombre y teléfono. En los demás idiomas solo se ofrece la búsqueda de lugares y negocios.

2. Mejorada la búsqueda de rutas con resultados más precisos y añadidas rutas en transporte público.

3. Audiodescripciones con IA: añadida la opción «Permitir audiodescripciones durante los diálogos y los comentarios», desactivada de forma predeterminada. Es especialmente útil para partidos de fútbol, combates de lucha libre y otros eventos deportivos en los que la narración continua dejaba poco o ningún espacio para las descripciones de Sonarpad, así como para vídeos musicales. Al activarla, las descripciones pueden sonar durante el habla o el canto sin superponerse entre sí. La elección se guarda en el proyecto para posteriores ediciones y regeneraciones. Si está desactivada, la protección habitual de los diálogos no cambia.

Version 0.9.25 – 2026-11-06

1. Añadida la sincronización en la nube entre Windows, Mac y móvil: favoritos de radio y TV, fuentes y carpetas personales de noticias, podcasts y favoritos de SonarTube. Conexión mediante código temporal. Los artículos favoritos se conservan donde son compatibles. Sincronización manual con eliminaciones y registros de diagnóstico. También se sincronizan las preferencias compatibles: tipo de búsqueda, ciudad del tiempo y modo de corte. Controles separados para colecciones y preferencias, con un límite de 32 KB para estas últimas. Configuración simplificada: al entrar por primera vez se elige iniciar o introducir un código; los dispositivos vinculados muestran las acciones de sincronización. Las opciones están separadas. Corregido el error de la entrada interna Artículos favoritos, que permanece local y no se trata como fuente RSS. La sincronización automática en segundo plano al iniciar y durante el uso agrupa los cambios. La ventana de nube muestra el estado y la última sincronización. Si el servidor no responde, la aplicación sigue disponible sin avisos automáticos; registra el error y reintenta con esperas crecientes. Las preferencias también transfieren la activación de Sonarpad sin volver a introducir el código.

2. SonarTube es el nuevo nombre de Reproducir audio en streaming y mantiene las funciones conocidas. Las búsquedas de YouTube permiten elegir Todo, Vídeos, Listas, Canales, Cursos o Podcasts. La selección se recuerda y no afecta a los enlaces directos.

3. Descargas en streaming: corregido el bloqueo antes de finalizar mediante la activación de tiempos de espera de red y reconexión. Ahora se notifican los errores de lectura en lugar de considerar un archivo incompleto como una descarga correcta.

4. SonarTube y SonarMusic: corregida la opción Ir al marcador. Los vídeos y las canciones vuelven a abrirse con la misma selección de calidad y las mismas alternativas automáticas que en la reproducción normal, y continúan desde la posición guardada. También se ha mejorado la compatibilidad con marcadores antiguos cuando es posible recuperar el enlace original.

5. Corte normal y avanzado: añadida una lista para guardar todo el archivo editado o una sola parte sin eliminar las demás.

6. Audiodescripciones con IA: añadida una recodificación H.264/AAC como último recurso si Gemini rechaza el vídeo y la preparación MP4 también falla por un códec incompatible, como DIV3 en archivos AVI antiguos. Primero se ejecutan los intentos existentes; el original no se modifica.

Version 0.9.24 – 2026-10-31

1. Reproducción en streaming de YouTube: corregidos los vídeos que se abrían sin sonido cuando el flujo directo terminaba sin datos de audio reproducibles. Sonarpad ahora detecta este error y reintenta automáticamente mediante yt-dlp/HLS.
2. PDF protegidos con contraseña: Sonarpad ahora solicita la contraseña en un campo accesible y abre el documento tras verificarla.
3. Añadida la opción «Guardar PDF sin contraseña» al menú Archivo: tras abrir el documento con la contraseña correcta, permite guardar una copia sin contraseña conservando el diseño y el contenido, sin modificar el original. El lector de pantalla anuncia esta posibilidad al abrirlo.

Version 0.9.23 – 2026-10-30

1. Audiodescripciones de YouTube: corregido un error de descarga en streaming que aparecía casi al terminar cuando el audio y el vídeo se descargaban por separado pero no se unían. Sonarpad ahora une las pistas completas mediante sus bibliotecas integradas, sin recodificar.

2. Audiodescripciones de YouTube: los archivos descargados ahora usan el título del vídeo. Si falta en el contexto de reproducción, Sonarpad lo recupera antes de guardar; el identificador del vídeo solo se usa cuando el título no está disponible.

3. Selección de voces: actualizar las listas ya no sustituye una selección sin guardar por la voz guardada anteriormente. La voz principal y las dos voces de diálogo conservan sus selecciones; elegir expresamente un perfil sigue aplicando sus ajustes.

4. Audiodescripciones con IA: ventana de progreso más fácil de consultar, también al reanudar trabajos interrumpidos. Porcentaje, segmento y estado aparecen en líneas separadas en un campo de texto navegable con las flechas. Tab alterna entre el campo y Cancelar; se conserva la barra nativa para NVDA.

5. Audiodescripciones con IA: Cancelar y cerrar la ventana durante el trabajo ahora solicitan confirmación Sí/No. El trabajo solo se interrumpe tras la confirmación expresa del usuario.

Version 0.9.22 – 2026-10-29

1. Audiodescripciones: añadido un intento final de recuperación de las frases excluidas por la estimación inicial de duración. Sonarpad comprueba la duración real de la voz y, si es necesario, vuelve a intentarlo con una velocidad un 10 % o como máximo un 15 % mayor, sin mover las descripciones ya insertadas ni superponerlas a los diálogos. Las descripciones recuperadas y su velocidad individual se guardan en el proyecto.

2. Voces de Google: corregido un error de inicio cuando Chrome bloquea temporalmente un archivo. Sonarpad reintenta automáticamente y, si el bloqueo persiste, prueba con Microsoft Edge manteniendo la misma voz de Google. El funcionamiento normal no cambia.

3. Descarga de listas de YouTube: añadido un reintento automático con un perfil alternativo de yt-dlp cuando un elemento falla por errores temporales del servidor, como HTTP 503. Corregido también el campo de progreso accesible: el porcentaje se actualiza sin tener que salir del campo y volver con Tab.

Version 0.9.21 – 2026-10-27

1. Reproducir audio en streaming y SonarMusic: corregidos los bloqueos de la interfaz al cargar vídeos de YouTube, con ventana de espera y mensajes de error traducidos. Si el servidor devuelve HTTP 500, se intenta automáticamente una fuente HLS alternativa sin cambiar la reproducción normal; el error solo se muestra si también falla la recuperación. Mejorado el diagnóstico de errores de carga.
2. SonarMusic: corregidas las acciones del menú contextual que aparecían en italiano al seleccionar otro idioma. Guardar medios, transcribir y crear audiodescripciones ahora utilizan el idioma seleccionado.

3. Gestor global de marcadores en Insertar: lista de todos los archivos, búsqueda, ordenación, filtros por antigüedad y archivos inexistentes, apertura en la posición guardada, borrado múltiple con confirmación y copias de seguridad. Fechas de apertura y actualización separadas, compatibilidad con bookmarks.json y accesibilidad NVDA/JAWS.

4. YouTube: tras una pausa prolongada, Sonarpad actualiza el enlace del vídeo e intenta reanudar la reproducción desde la posición anterior. Un monitor del progreso intenta recuperar las transmisiones bloqueadas con un número limitado de reintentos. Las páginas de resultados de búsqueda se guardan en caché para conservar el orden, la selección y el foco al volver del reproductor. Los resultados conservan el orden original del proveedor, por lo que los canales pueden aparecer en primer lugar cuando corresponda. Se amplía la recuperación ante errores HTTP 403/500 y formatos temporalmente no disponibles, sin eludir las restricciones de contenido privado o protegido mediante DRM.
5. Descarga de vídeos: añadida la opción Automático (formato original), que deja a yt-dlp elegir el formato sin imponer WebM, MP4 ni una pista concreta; WebM sigue exigiendo un formato WebM auténtico. El archivo conserva su extensión real. SonarMusic: copiar enlaces de canciones, álbumes, artistas y listas con Ctrl+C o desde el menú contextual, también en favoritos.
6. Grabación de podcasts: añadido el botón «Cancelar y descartar» junto a «Detener y guardar». Tras la confirmación, detiene la grabación actual, incluso si está en pausa, y elimina los archivos temporales sin guardar ningún archivo de audio. «Detener y guardar» sigue funcionando como antes.
7. Exportación de audio y audiodescripciones: corregido un error al crear MP3 cuando cambia la frecuencia de muestreo. Mejorados el remuestreo, el tratamiento de las muestras finales, también en otros formatos, y la compatibilidad con las frecuencias admitidas por los codificadores.

Version 0.9.20 – 2026-10-25

1. Tiempo: mejoradas las etiquetas de ubicación en los resultados de búsqueda y las ciudades recientes. Cuando están disponibles, se muestran también el condado o distrito, la región y el país para distinguir localidades con el mismo nombre. Se evitan nombres repetidos y se mantiene la compatibilidad con las ciudades guardadas anteriormente.
2. Actualizadas las guías con instrucciones detalladas para Cortar archivo multimedia y SonarMusic, incluidos atajos de teclado, navegación con lectores de pantalla, edición avanzada, búsquedas y favoritos.
3. Cortar archivos multimedia: atajos opcionales al estilo GoldWave con corchetes y Supr, proyectos .sonarcut para reanudar sin recomprimir audio y copias de seguridad antes de reemplazar archivos exportados.
4. Cortar archivo multimedia: nueva opción para sobrescribir el original tras confirmación, con exportación temporal segura, copia de seguridad automática y actualización de la línea de tiempo.
5. Cortar archivo multimedia: añadido Borrar marcadores (Alt+0) para reiniciar una selección equivocada sin mover la reproducción ni deshacer cortes aplicados.
6. Cortar archivo multimedia: se recuerdan las preferencias de teclas GoldWave y sobrescritura del original después de reiniciar, manteniendo confirmación y copias de seguridad.
7. YouTube y SonarMusic: etiquetas más claras para identificar canales, listas de reproducción, álbumes y artistas. Se vuelven a mostrar las visualizaciones cuando están disponibles y la duración se expresa en horas, minutos y segundos, sin repetir metadatos.
8. Reproducir audio en streaming: corregido el número de suscriptores de los canales en los nuevos resultados de YouTube, distinguiéndolo del identificador. También se verificó la información de suscriptores de los artistas de SonarMusic cuando está disponible.
9. Guardar contenido multimedia: restablecidas las descargas WEBM mediante yt-dlp con la mejor calidad disponible. Las pistas de audio y vídeo separadas se unen sin recodificar con las bibliotecas FFmpeg incluidas, sin ffmpeg.exe externo.

Version 0.9.19 – 2026-10-24

1. Audiodescripciones: la división tras largos intervalos sin espacio para narrar ahora usa la misma pausa mínima que las descripciones y reconoce también las pausas breves.

Version 0.9.18 – 2026-10-24

1. Añadido Cortar archivo multimedia en Herramientas → Multimedia: corte guiado y avanzado de audio y vídeo, escucha del corte, ajuste preciso y restauración de partes eliminadas. La reproducción omite los cortes aplicados. Incluye rotación de vídeo y pista de audio adicional con volúmenes ajustables y repetición. Guardado con progreso real y cancelación mediante las bibliotecas FFmpeg incluidas, sin ejecutables externos; instrucciones habladas y controles accesibles.
2. Añadida un área de comandos en Cortar archivo multimedia para usar órdenes de corte con el teclado sin Alt ni Ctrl. F1 lee la lista de teclas disponibles.
3. Añadido Convertir carpeta en Herramientas → Multimedia (Alt+Shift+Q), con los controles de Mac: conversión por lotes de audio y vídeo, calidad e imagen para crear vídeo desde audio. Incluye progreso real, cancelación, resumen de errores y protección de archivos existentes. Utiliza solo las bibliotecas FFmpeg incluidas.
4. Añadido Unir archivos multimedia en Herramientas → Multimedia (Alt+Shift+Y): une archivos de audio o vídeo en el orden elegido, con botones para añadir, quitar y reordenar archivos, selección del formato de destino, progreso real y cancelación. Los vídeos también pueden unirse en un archivo de audio.
5. Cortar multimedia: añadida la opción «Insertar multimedia antes de la parte seleccionada…» para insertar audio o vídeo conservando los cortes. La reproducción y la exportación siguen el nuevo orden; la parte insertada se puede dividir, eliminar y restaurar. Las partes solo de audio tienen un fondo negro en los vídeos.
6. Mejorada la reproducción de libros DAISY: el siguiente capítulo comienza automáticamente y los desplazamientos hacia delante y atrás con las flechas atraviesan los límites entre capítulos. Las subsecciones no se repiten y el anuncio de fin de lectura se escucha solo al terminar el libro.
7. Añadido el indonesio (Bahasa Indonesia), con interfaz, guía y traducciones de las nuevas herramientas multimedia. Gracias a Muhammad por su contribución a la traducción.

8. Añadido SonarMusic en Multimedia: búsqueda de canciones, álbumes, artistas, listas y vídeos musicales, sugerencias al escribir, navegación y paginación. Las pistas permiten reproducción, guardado, transcripción y audiodescripción con IA mediante las herramientas multimedia existentes.
9. Se han agilizado la búsqueda y la apertura de vídeos de YouTube.
10. Mejoradas las audiodescripciones: al activar la lectura de textos en pantalla, también se leen los créditos finales que Gemini puede identificar.
11. Mejorada la sincronización de las audiodescripciones: corregido un problema por el que, tras largos tramos sin espacio para la narración, Gemini podía seguir describiendo escenas anteriores en lugar de la escena actual.
12. Audiodescripciones: si una frase no cabe en el intervalo disponible, Sonarpad intenta regenerarla con la velocidad de síntesis aumentada un 10 % o, si es necesario, un 15 %, comprobando su duración real. La velocidad se guarda solo para esa descripción y se conserva al editarla, previsualizarla y exportarla de nuevo; las demás frases no cambian.

13. Audiodescripciones: la pausa mínima necesaria se reduce a 1,5 segundos. Sonarpad puede generar más descripciones, también en las pausas breves que antes no se aprovechaban.
14. Reproducción de archivos de la misma carpeta: Pista anterior y Pista siguiente, también con Ctrl+RePág y Ctrl+AvPág, ahora recorren los archivos de audio y vídeo por nombre. Una nueva casilla en Opciones → Audio, desactivada de forma predeterminada, permite reproducir automáticamente el siguiente archivo multimedia al terminar el actual. La preferencia se guarda; los controles manuales también funcionan con la casilla desactivada.

Version 0.9.17 – 2026-10-15

1. Añadida una comprobación inicial de Microsoft Visual C++ Redistributable x64 con un diálogo accesible y el enlace oficial si falta o no funciona. El inicio ya no depende de estas DLL, lo que permite mostrar el aviso incluso sin el componente.
2. Corregido un posible bloqueo de la reproducción al avanzar o retroceder: Sonarpad ahora procesa correctamente varios mensajes de mpv recibidos juntos y deja de esperar si se cierra el canal de comunicación.
3. Corregida la carga de idiomas y voces en los ajustes de voz de las audiodescripciones, también al reanudarlas: al cambiar a Microsoft se cargan las voces que faltan y los resultados de otros motores ya no sobrescriben la selección actual. Si falla la carga, se muestra un mensaje y el botón Recargar voces.
4. Añadido el envío de diagnósticos al autor por correo, con nombre opcional, descripción del problema y ZIP adjunto. Se mantienen el guardado manual y el reintento tras errores; se eliminan las credenciales. Una dirección de email opcional permite al desarrollador responder directamente al informe.

Versión 0.9.16 – 2026-10-14

1. Corregida la ventana de creación de audiodescripción con IA: durante el proceso, el porcentaje identifica claramente el progreso, sin confundirse con el volumen de la película o la tasa de bits. Etiquetas actualizadas en los 17 idiomas.

2. Convertir audio pasa a llamarse Convertir medios y se mueve de Voz a Herramientas → Multimedia, manteniendo Ctrl+Shift+A. Admite conversión de audio, extracción de audio de vídeos, MP4/AVI/MOV, vídeos creados con audio e imagen y WAV de 16/24/32 bits o 32 bits flotantes, solo con las bibliotecas FFmpeg incluidas, sin ffmpeg.exe.

3. Corregidas la conversión OGG y la temporización y el entrelazado de las pistas AVI. Los archivos temporales evitan que un error o una cancelación reemplacen un destino existente. Probadas 60 conversiones con fragmentos reales de unos 30 segundos.

4. La creación de audiodescripción con IA está disponible para flujos de vídeo compatibles abiertos desde Reproducir audio en streaming, aunque no se muestre el vídeo.

5. Corregida la selección de formatos para descargar audiodescripciones, aceptando flujos sin datos de códec. Eliminada la preferencia por 720p que podía seleccionar un flujo mucho más lento que Guardar medios. Añadidos a los registros velocidad, tamaño, formato, tiempo transcurrido y progreso de descarga.

6. Mejorada la reanudación de audiodescripciones interrumpidas, incluidos puntos de guardado antiguos y segmentos de compatibilidad. Los cambios de formato conservan los segmentos completados cuando coinciden sus límites temporales; si no, se detiene sin perder el progreso guardado. Guardado más seguro y conservación de las referencias temporales de las escenas.

7. Actualizada la caché del bridge de audiodescripción de v10 a v11: se descarga de nuevo en el primer uso tras actualizar. El bridge debe recompilarse y publicarse con esta versión.
8. Mejorado y ampliado el catálogo de radios para ofrecer una selección más rica y completa.


---

Versión 0.9.15 – 2026-10-14

1. Audiodescripciones: añadida una opción para permitir descripciones durante vocalizaciones no verbales.

2. Corregida la navegación por teclado en Opciones → Audio: Tab permite recorrer los controles y Esc cierra correctamente la ventana, también al utilizar el temporizador de apagado.

3. Añadido el ajuste del volumen de la película en Crear audiodescripción y Editar proyecto de audiodescripción, con una vista previa automática de la película y la voz elegida que utiliza la misma reducción automática del audio (ducking) que la exportación final.

4. Añadido un selector de tono en los ajustes de voz de las audiodescripciones. El tono elegido se recuerda y se guarda en los proyectos.

---

Versión 0.9.14 – 2026-10-12

Voces de Edge, audiolibros y audiodescripciones
1. Voces de Edge más fiables. Sonarpad utiliza ahora la conexión de voz más reciente de Microsoft Edge para leer textos y crear audiolibros. Si no está disponible, puede probar automáticamente la conexión anterior. Se conserva la voz elegida.

2. Menos interrupciones. Si Microsoft rechaza una solicitud o se corta la conexión, Sonarpad vuelve a intentarlo por su cuenta y espera cuando hace falta. Ya no abandona el trabajo después de unos pocos intentos y siempre puedes pulsar Cancelar.

3. Sin frases cortadas. Si una parte del audio llega incompleta, Sonarpad la descarta y vuelve a generar únicamente esa parte, conservando lo que ya estaba terminado. Los audiolibros y las audiodescripciones siguen admitiendo hasta 8 solicitudes simultáneas.

4. Diagnósticos más claros. El registro indica qué conexión de Edge ha producido realmente el audio, para facilitar la búsqueda de problemas.

5. Progreso más ordenado. Al guardar archivos o exportar audiodescripciones, el porcentaje solo se registra cuando cambia. Se evitan miles de mensajes iguales y la barra de progreso sigue funcionando con normalidad.

---

Versión 0.9.13 – 2026-10-11

Audio y lectura
1. Se añadió un temporizador de apagado global en Opciones → Audio, desactivado de forma predeterminada, con intervalos de 10 a 120 minutos en pasos de 10 minutos, como en la versión móvil. Se aplica tanto a la lectura de documentos como a la reproducción de audio y vídeo, incluidas las transmisiones gestionadas. Al finalizar el tiempo, detiene la lectura o la reproducción mediante los controles habituales. Solo se configura desde las opciones de audio; no se añadieron comandos al menú de reproducción.

Documentos PDF
2. Corregida la exportación de caracteres acentuados y Unicode a PDF (por ejemplo, á, è y é). Sonarpad ahora incrusta una fuente Unicode TrueType instalada en Windows, evitando textos dañados como «Ã¨» al volver a abrir el PDF. Se conservan la maquetación, el encabezado y la numeración de páginas.



Audiodescripción con IA – estabilidad y recuperación
3. `generation_in_progress` se interpreta como una espera normal. El cliente conserva la misma clave de idempotencia y reintenta fallos temporales de red o servidor sin iniciar otra generación de pago.
4. Al borrar un archivo ya subido, una respuesta `401 invalid_session` permite renovar la sesión una sola vez.
5. Al cancelar, el proceso Python finaliza sin mostrar un error engañoso del canal de salida cerrado. Los puntos de control y la función Reanudar audiodescripción interrumpida siguen intactos.
6. FFmpeg utiliza un fallback aislado únicamente ante paquetes de audio corruptos repetidos; los archivos normales siguen el proceso anterior.

7. Se actualizó la caché del puente de audiodescripción a `audio_description_bridge_v9.exe`. Tras actualizar Sonarpad, el puente volverá a descargarse en el primer uso; se eliminarán las cachés antiguas cuando sea posible. La canalización Gemini/Pyannote permanece intacta. Antes de publicar la versión, se debe recompilar el puente Python y sustituir el archivo `audio_description_bridge.exe` de la versión 0.7 de Sonarpad-Tools en GitHub.

Reproductor, YouTube y streaming
8. Corregido Ir al tiempo (Ctrl+T) en vídeos de YouTube reproducidos con MPV. El cuadro de diálogo existente ahora permite saltar a un tiempo mediante MPV y el menú habilita el desplazamiento en vídeos web compatibles. Se mantienen las restricciones de la televisión en directo y las transmisiones BASS directas.

9. Ir al tiempo (Ctrl+T) y los controles de desplazamiento se aplican ahora a todo el contenido bajo demanda: RaiPlay, audiodescripciones de Rai y Sonarpad, La7 Play y YouTube. MPV reconoce la pestaña activa aunque el proveedor cambie la URL de reproducción. Los canales de TV y las emisiones en directo siguen sin permitir saltos. La canalización de audiodescripción no cambia.

10. Corregido Ir al tiempo (Ctrl+T) para vídeos locales AVI, MP4, MKV y otros formatos reproducidos mediante MPV. Sonarpad relaciona el archivo activo con su pestaña aunque varíen las mayúsculas o las barras de la ruta de Windows. No se modifica BASS ni la reproducción; los canales de TV y los directos siguen excluidos.

11. Mejorada la recuperación FFmpeg para audiodescripciones de vídeos con sonido dañado. Se cuentan también los paquetes inválidos intercalados con los válidos, deteniendo los bucles de decodificación. Solo entonces se recupera el audio mediante las bibliotecas FFmpeg ya incluidas en Sonarpad (avformat, avcodec y swresample), saltando breves segmentos dañados con límites estrictos. Se rechazan los WAV incompletos; no se necesita ffmpeg.exe externo. La canalización habitual Gemini/Pyannote no cambia.

Lectura de PDF y OCR japonés
12. Mejorada la importación de manuales de japonés e inglés. Los PDF escaneados utilizan el OCR de Windows ya existente y, si está instalada la capacidad OCR japonesa (ja-JP), reconocen hiragana, katakana y kanji. Se combinan los resultados por posición, conservando líneas y columnas claramente identificables. En los PDF con texto Unicode japonés se respetan los saltos de línea. Se mantienen los marcadores de página; no se requieren servicios en la nube ni ejecutables externos.

13. La instalación del OCR japonés es ahora opcional: al abrir PDF escaneados ya no aparece ningún aviso. Quien lo necesite puede usar Herramientas > Lectura y contenido para iniciar la instalación. Se solicita confirmación antes de instalar el componente oficial de Windows. El OCR normal y las audiodescripciones no cambian.

15. La instalación opcional del OCR japonés muestra ahora una ventana de progreso accesible en Sonarpad. Los porcentajes aparecen solo cuando Windows los informa, sin simular avances. Al terminar se comunica el resultado y si hay que reiniciar. La apertura habitual de PDF no muestra avisos de instalación. La ventana incluye ahora el botón Cancelar y utiliza la instalación de Windows PowerShell.

16. Al volver a exportar un MP3 desde un proyecto de audiodescripción, Sonarpad abre una ventana independiente y accesible con el progreso y el botón Cancelar. NVDA y JAWS ya no recorren los controles deshabilitados del editor del proyecto.

Versión 0.9.12 – 2026-10-02

Grabación de pódcast
1. Se añadió un modo adaptativo y conservador contra el jitter en la grabación del micrófono. En los sistemas normales Sonarpad mantiene sin cambios la sincronización existente; solo cuando una sesión presenta jitter persistente de los tiempos WASAPI inferior a aproximadamente 1 ms deja de estirar o comprimir cada pequeña variación de paquete y conserva esos paquetes del micrófono de forma continua. Las desviaciones mayores, las discontinuidades reales de WASAPI y los errores de tiempo siguen usando la corrección existente. El diagnóstico ahora indica si se activó el modo alternativo y cuántas pequeñas variaciones se ignoraron.

Audiodescripción con IA
1. Se añadió un fallback conservador para grabaciones válidas cuyo flujo de vídeo comienza con un pequeño desfase temporal repetido que podía provocar el error “invalid Gemini chunk timeline”. Sonarpad sigue probando primero la línea de tiempo normal y el fallback existente para el drift; solo si ambos fallan y los fragmentos muestran un start-time pequeño, coherente y repetido, normaliza ese desfase únicamente en los fragmentos afectados. Los desfases incoherentes o grandes siguen rechazándose, por lo que los vídeos que ya funcionan continúan usando la pipeline normal sin cambios. El diagnóstico ahora también muestra la duración y el start-time de los fragmentos cuando la línea de tiempo sigue siendo inválida.

2. Corregido otro caso de `invalid Gemini chunk timeline` observado en algunas grabaciones de TV/directos. Cuando FFmpeg produce exactamente el número esperado de fragmentos de análisis pero una pequeña minoría de contenedores informa duraciones no plausibles, Sonarpad conserva las duraciones medidas de los fragmentos normales, sustituye solo los valores claramente anómalos por la duración prevista por la segmentación y aplica como máximo un reajuste final del 6 %. Este fallback solo se usa después de que fallen las rutas de timeline existentes; los vídeos normales no cambian y las grabaciones con errores temporales generalizados o incoherentes siguen rechazándose.

Reproductor, YouTube y streaming
1. Corregido el aislamiento del foco durante la reproducción multimedia. Mientras esté activa una pestaña de reproducción BASS o MPV administrado, Tab/Mayús+Tab ya no pueden entrar en controles ocultos del editor o del panel de voces, y los comandos del reproductor como Espacio siguen asignados a la reproducción en vez de activar controles ajenos deshabilitados como Streaming. También se ignoran las solicitudes diferidas de devolver el foco al editor mientras la pestaña actual sea un reproductor, sin cambiar las pestañas normales del editor ni los cuadros de diálogo modales.

2. Corregido el retorno a YouTube/MPV después de la vista previa de una audiodescripción con IA. Al cerrar la vista previa, si la pestaña actual sigue representando el mismo vídeo de YouTube, Sonarpad realiza una única comprobación diferida de recuperación y reinicia MPV solo si no están ya activos ni MPV ni BASS. Así se elimina el estado temporal de “pestaña de reproductor sin reproductor” sin crear procesos duplicados ni bucles de reinicio.

3. Mejorados los enlaces directos de YouTube pegados en “Reproducir multimedia desde streaming”. Si el título todavía no se conoce por la búsqueda de YouTube, Sonarpad obtiene ahora el título real del vídeo mediante yt-dlp y lo utiliza para el reproductor y la pestaña, evitando cuando sea posible dejar una dirección `watch?v=...`.

4. Corregidos los nombres de archivo al descargar desde reproducción directa de YouTube/streaming. Antes de Guardar como, Sonarpad vuelve a consultar un título de YouTube que falte y normalmente propone el título real del vídeo. Si aun así no se puede obtener, YouTube usa ahora `youtube_<video-id>` en lugar del genérico `stream_media`; `stream_media` queda únicamente como fallback para streams que no sean de YouTube.

5. Corregido un bucle infinito al pulsar Esc con enlaces directos de YouTube que contienen parámetros de Mix/lista de reproducción. Si yt-dlp recurre desde una URL de este tipo a un solo vídeo sin abrir un nivel real de colección o búsqueda, al detener la reproducción se vuelve ahora al editor en lugar de reabrir el mismo stream. Los niveles reales de búsqueda, lista de reproducción y colecciones anidadas siguen restaurándose como antes.

6. Corregidos los enlaces directos de vídeos de YouTube que también contienen parámetros de Mix/lista de reproducción. Cuando una URL pegada incluye explícitamente `watch?v=<video-id>`, Sonarpad da ahora prioridad a ese ID de vídeo sobre los parámetros accesorios `list=` e `index=`, por lo que la semilla de un Mix de YouTube ya no puede sustituir el vídeo solicitado. Las URL reales `/playlist?list=...` siguen abriéndose como colecciones.


Versión 0.9.11 – 2026-09-22

Guardado de archivos
1. Corregido Guardar como: cuando un documento ya abierto desde el disco se guarda con un nombre nuevo, el cuadro de guardado ahora se abre en la misma carpeta que el archivo original, en lugar de comenzar en la carpeta predeterminada configurada o en OneDrive. Los documentos nuevos siguen usando la carpeta de guardado configurada.

Voces de Google
1. Se añadió un modo alternativo seguro para iniciar las voces de Google: si Chrome se cierra antes de que el entorno de Google TTS esté listo, Sonarpad vuelve a intentarlo automáticamente con Microsoft Edge cuando está disponible. En los equipos donde las voces de Google ya funcionan, el uso actual de Chrome no cambia.

2. Mejorado el diagnóstico de los raros fallos al iniciar el navegador usado por las voces de Google: stdout y stderr de Chrome o Edge se escriben en el diagnóstico de Sonarpad solo cuando el navegador se cierra antes de que el runtime de Google TTS esté listo. Los inicios correctos no añaden la salida del navegador al diagnóstico.

Versión 0.9.10 – 2026-09-16

Audiodescripciones
1. Mejoradas las audiodescripciones sustituyendo el carácter `_` (guion bajo) por un espacio, para evitar que la síntesis de voz pronuncie ese carácter en las audiodescripciones.

Versión 0.9.9 – 2026-09-15

Audiodescripción con IA
1. Añadido un fallback aislado para vídeos de origen sin pista de audio, sin modificar la canalización que ya funciona. Sonarpad intenta siempre primero la exportación normal; solo si FFmpeg indica que falta el flujo de audio y Sonarpad confirma que el archivo no contiene ninguna pista de audio, crea una fuente silenciosa con la misma duración y mezcla sobre ella las descripciones sintetizadas. Al exportar sobre el vídeo original, se reutiliza después la ruta de mux de vídeo+audio ya existente. Los vídeos que ya contienen audio siguen exactamente la ruta normal.

2. Ampliado el fallback estrictamente aislado para la ausencia de descripciones sin modificar la canalización normal de audiodescripción. Sonarpad sigue ejecutando primero el análisis existente; solo cuando termina sin descripciones utilizables ofrece el segundo intento en modo Breve, usando la misma canalización y manteniendo activas todas las restricciones de silencio y de no superposición con los diálogos. Si ese segundo intento tampoco puede insertar una descripción, Sonarpad solicita ahora permiso explícito para un último fallback. Solo tras elegir Sí reutiliza las descripciones breves ya generadas por Gemini y guardadas en el checkpoint del segundo intento, y las mezcla en sus tiempos visuales con ducking, permitiendo breves superposiciones con los diálogos. Pyannote, el bridge de Gemini, las reglas normales de alineación, la planificación TTS y los dos primeros recorridos de análisis no se modifican. Si el usuario rechaza el intento, o no hay descripciones generadas para reutilizar, Sonarpad termina correctamente con un mensaje localizado.

3. Perfeccionado el fallback aislado cuando no quedan descripciones utilizables, sin modificar la canalización normal de audiodescripción. Si la verbosidad elegida inicialmente ya es Breve y el análisis termina sin descripciones utilizables, Sonarpad omite ahora el segundo análisis redundante de Gemini y, cuando hay descripciones generadas reutilizables, pregunta directamente si se desea usar el fallback final con superposición de diálogo. Si la verbosidad inicial es Estándar o Detallada, se mantiene el intento Breve incluso cuando las pausas disponibles son muy cortas: en ese caso también sirve para generar una descripción más corta para el posible fallback final, reduciendo el tiempo durante el cual la narración cubre el diálogo. Pyannote, el bridge de Gemini y las reglas normales de silencios y alineación permanecen sin cambios.

Grabación de pódcast
1. Añadido un fallback conservador para la posición del dispositivo del micrófono con algunos controladores WASAPI problemáticos, sin cambiar la grabación en los sistemas que ya funcionan. Solo se activa tras desajustes persistentes de posición: 24 consecutivos o al menos un 80 % en 64 paquetes limpios. Los `DATA_DISCONTINUITY` reales de WASAPI y los errores de marca de tiempo siguen siendo autoritativos, y la captura del audio del sistema no cambia.

YouTube y streaming
1. Se corrigieron las descargas de YouTube fallidas iniciadas desde el menú contextual de los resultados. Los errores conocidos de yt-dlp para vídeos exclusivos de miembros del canal se transforman ahora en el mensaje localizado de Sonarpad, en lugar de mostrar el texto inglés sin procesar. Después de cerrar el error, Sonarpad restaura el foco cuando ha terminado realmente el menú contextual/bucle modal nativo, volviendo de forma fiable a la lista de resultados con el teclado activo. La pipeline normal de descargas correctas no cambia.

2. Se ha alineado el filtro preventivo con SonarTube móvil: en los resultados de búsqueda y al explorar canales/listas de reproducción se ocultan los vídeos para los que YouTube/yt-dlp no devuelve ningún dato de visualizaciones. Los canales y las listas siguen visibles y los vídeos reales con 0 visualizaciones se conservan. La gestión localizada del error de contenido exclusivo para miembros permanece como segundo respaldo. La descarga múltiple de listas no cambia.

Versión 0.9.8 – 2026-09-12

Audiodescripción con IA
1. Se añadió una recuperación conservadora para la exportación multicanal sin cambiar la canalización de los archivos que ya funcionan. Sonarpad sigue usando primero la distribución de canales original y solo completa un último fotograma PCM incompleto cuando es necesario. Si aun así el WAV intermedio multicanal falla porque el número de muestras no es múltiplo del número de canales, Sonarpad vuelve a intentar automáticamente solo esa exportación en estéreo. Las exportaciones mono, estéreo y multicanal que ya funcionan no cambian.

Tema oscuro y accesibilidad
1. Corregido un problema por el que el tema oscuro interfería con los cuadros de diálogo nativos de Windows y los mensajes de confirmación. Sonarpad ya no aplica su subclass personalizado del tema oscuro a los árboles de diálogo del sistema `#32770`, por lo que Abrir/Guardar, la exportación de diagnósticos y los MessageBox siguen gestionados por Windows y reciben correctamente el foco de teclado/NVDA. También se corrigió la duración en memoria de la extensión ZIP predeterminada del cuadro Guardar de diagnósticos.

Versión 0.9.7 – 2026-09-11

Audiodescripción con IA
1. Se añadió la opción “Crear la audiodescripción en el archivo de vídeo original”. Cuando está activada, Sonarpad ahora prefiere MP4: copia el flujo de vídeo original sin recodificarlo e inserta la pista de audiodescripción mezclada. Si FFmpeg informa de una incompatibilidad del contenedor o de escritura de paquetes al crear el MP4, Sonarpad vuelve a intentar automáticamente la misma exportación como MKV, también sin recodificar el vídeo. También se puede elegir MKV de forma explícita. En este modo se ignoran las pausas extendidas para mantener sincronizados audio y vídeo.

2. Se mejoró el nuevo análisis de segmentos en los proyectos de audiodescripción guardados. La ventana usa ahora el acceso a IA ya configurado en la ventana principal Crear audiodescripción, por lo que ya no duplica la clave API, el crédito de Sonarpad AI ni la selección del modelo. Un segmento vuelto a analizar conserva ahora todo el grupo de descripciones del proyecto pertenecientes a ese fragmento de análisis, en lugar de solo la primera o la más cercana; todas las descripciones del grupo se marcan como vueltas a analizar y “Aplicar segmento y volver a exportar MP3” aplica todo el grupo de una vez. Las vistas previas de las pausas extendidas se sintetizan directamente en lugar de buscar su posición en el MP3 exportado, evitando que la vista previa empiece con audio de la película o corte la descripción.

3. Se mejoró el fallback conservador de medios de Gemini sin modificar el flujo que ya funciona. El HTTP 400 `INVALID_ARGUMENT` sigue activando fragmentos MKV más pequeños (unos 15 MB) y después fragmentos MP4 compatibles. Además, si Gemini acepta un fragmento cargado pero su procesamiento termina en `FAILED`, Sonarpad vuelve a cargar exactamente ese fragmento una vez y solo después usa el fallback MP4; los reintentos del Code 13 del servidor se limitan a tres antes del mismo fallback, evitando esperas infinitas. Los errores de red, cuota, autenticación o síntesis no activan este recorrido.

4. Corregida la persistencia de las credenciales de IA al cambiar el modo de acceso. La clave API personal de Gemini y el código de acceso de Sonarpad AI se guardan ahora de forma independiente: al pasar de Clave API personal a Sonarpad AI, o viceversa, ya no se borra la credencial inactiva. La clave de Gemini también se guarda cuando su campo pierde el foco.

5. Se añadió un verdadero botón Cancelar para “Volver a analizar segmento” y “Aplicar segmento y volver a exportar MP3”. La barra de progreso permanece activa y Cancelar ahora interrumpe la preparación FFmpeg del segmento, el proceso de IA, la validación TTS y la exportación final en cuanto la fase actual puede detenerse con seguridad. La aplicación de un segmento vuelto a analizar ahora es transaccional: el proyecto y el archivo multimedia existentes solo se sustituyen después de una reexportación correcta; si se cancela, los archivos anteriores quedan intactos y la propuesta vuelve a estar disponible para otro intento.

6. Corregido el reanálisis de segmentos para descripciones situadas fuera del primer chunk de Gemini. El segmento aislado se envía ahora al worker existente con una línea temporal local que empieza en 0 y después se vuelve a asociar a su posición absoluta en el proyecto, evitando `Invalid prepared chunk timeline at chunk 1` sin cambiar la canalización normal de audiodescripción.

7. Se rehízo el reanálisis de segmentos de proyectos guardados para usar los mismos controles de seguridad que la creación completa de audiodescripciones. El fragmento seleccionado usa ahora la misma extracción de audio mono a 16 kHz y el mismo análisis de diálogos/silencios con Pyannote, las mismas reglas temporales y los mismos fallbacks de Gemini, la misma síntesis TTS real con la voz del proyecto y el mismo planificador final para una colocación segura y las pausas extendidas. Al aplicar el segmento, Sonarpad conserva los nuevos tiempos absolutos ya verificados y actualiza la protección de Pyannote para ese fragmento; se eliminó la solución especial anterior de la vista previa para textos reanalizados demasiado largos.

8. Corregido el reemplazo estructural del segmento después del reanálisis completo. Sonarpad ya no exige que el segmento recién verificado tenga exactamente el mismo número de descripciones que el proyecto guardado: las descripciones antiguas de ese chunk se sustituyen por todo el resultado seguro de la canalización completa, por lo que un segmento con 10 descripciones puede pasar correctamente a 9 (o 11). El editor muestra de inmediato la nueva cantidad y los nuevos tiempos para la vista previa, mientras el proyecto y el archivo multimedia guardados no cambian hasta que “Aplicar segmento y volver a exportar MP3” termina correctamente.

9. Se ha rediseñado el reanálisis de segmentos para tratar el fragmento físico seleccionado como una auténtica minipelícula autónoma. Sonarpad pasa ahora esa minipelícula directamente a la misma función `create_audio_description` utilizada por la creación completa normal, de modo que vídeo y pista de audio comparten la misma línea de tiempo local y se ejecutan sin una implementación separada de reanálisis los controles normales de Pyannote, Gemini, TTS real, planificación y seguridad. Solo al terminar esa canalización normal se desplazan los tiempos locales resultantes a la posición original de la película.

Edición de texto
1. Se mejoró “Unir líneas partidas” en Editar > Texto. Sin selección procesa todo el documento; con una selección actúa solo sobre las líneas seleccionadas. Ahora reconstruye párrafos completos uniendo líneas consecutivas incluso cuando una frase termina con puntuación; las líneas en blanco siguen separando párrafos y se conservan las listas numeradas o con viñetas.

10. Corregida la sincronización temporal de la reanalización al volver a situar el minivídeo analizado en la película original. Sonarpad aplica ahora la misma reconciliación pequeña de duración de los segmentos usada por el análisis completo a las descripciones, Visual Evidence y los intervalos de diálogo protegidos, evitando desplazamientos subsegundo que puedan llevar la narración sobre el diálogo.

Versión 0.9.6 – 2026-09-09

1. Corregidos los bloqueos de algunas voces SAPI4 con el seguimiento del cursor activado. El puente espera ahora a que la síntesis termine realmente, manteniendo activo el seguimiento.

2. Corregidos la sincronización entre micrófono y audio del sistema y los clics causados por el redondeo de las marcas de tiempo al grabar podcasts. También se aplica al guardar las fuentes por separado.

3. La síntesis SAPI5 de audiodescripciones se ejecuta ahora en procesos separados. Si falla, se reintenta con menos concurrencia, conservando las descripciones correctas y recordando el límite que funciona para esa voz.

Versión 0.9.5 – 2026-09-07

Audiodescripción con IA
1. Mejorada la resistencia cuando Gemini devuelve temporalmente `MALFORMED_RESPONSE` sin contenido utilizable. Sonarpad ahora vuelve a intentar exactamente el mismo fragmento hasta tres veces, con una breve espera entre intentos, en lugar de detener inmediatamente toda la audiodescripción. Las respuestas normales de Gemini, los bloqueos de seguridad, los errores de límite de tokens y el comportamiento actual de los puntos de control permanecen sin cambios.

2. Corregido otro caso poco frecuente de `invalid Gemini chunk timeline` con algunos vídeos cuyos fragmentos preparados por FFmpeg informan de una pequeña desviación acumulada de duración. Sonarpad mantiene sin cambios la ruta normal cuando la línea de tiempo es válida y utiliza un reajuste conservador solo cuando la línea de tiempo normal fallaría y la diferencia total es pequeña; las discrepancias grandes o sospechosas siguen produciendo un error.

3. Añadido el servicio opcional Sonarpad AI para las audiodescripciones con IA. Los usuarios pueden seguir usando su propia clave API de Gemini o elegir el servicio Sonarpad e introducir un código Sonarpad personal. El código se protege con Windows DPAPI. En el modo de servicio, los fragmentos de vídeo preparados se cargan directamente desde el PC del usuario a Google mediante una URL temporal de carga de Google; sonarpad.com no recibe ni almacena los bytes del vídeo. El backend solo autoriza el acceso, impone el modelo Gemini/Standard y los límites de uso, contabiliza el consumo y devuelve la respuesta de Gemini.

4. Mejorada la edición de proyectos de audiodescripción guardados. Ahora se pueden modificar varias descripciones seguidas sin tener que aplicar cada cambio inmediatamente. Los cambios permanecen en memoria; al pulsar “Aplicar texto”, Sonarpad comprueba cada descripción modificada con su intervalo guardado y después guarda juntas todas las modificaciones válidas. Si una descripción no cabe en su intervalo, el foco vuelve a ella sin perder los demás cambios pendientes.

5. Añadido “Ajustar voz” inmediatamente antes de “Crear audiodescripción”. La nueva ventana permite elegir motor, voz, velocidad y volumen e incluye “Probar voz”. Al pulsar OK, el foco vuelve exactamente a “Ajustar voz” y los valores elegidos se aplican a la audiodescripción que se va a crear. Si no se usa esta ventana, la síntesis permanece exactamente como antes.


6. Se ampliaron los controles de voz en los proyectos de audiodescripción guardados. En Modificar proyecto, además del motor y la voz, ahora están disponibles la velocidad, el volumen y “Probar voz”. Al aplicar los parámetros de voz, Sonarpad vuelve a comprobar todas las descripciones existentes con los nuevos parámetros de síntesis y reconstruye el MP3 solo si todas siguen entrando en sus intervalos guardados. Se reutilizan los intervalos sin diálogo, los tiempos de Visual Evidence, las descripciones de Gemini y el análisis temporal del proyecto sin volver a ejecutar el análisis de IA.

Versión 0.9.4 – 2026-09-04

Audiodescripción con IA
1. Corregido un problema con vídeos Matroska/WebM que contienen una marca de tiempo inicial interna inusualmente alta y podían detener la generación de la audiodescripción con el error “invalid Gemini chunk timeline”. Sonarpad ahora normaliza la duración del archivo de origen y de los fragmentos de Gemini solo cuando detecta este patrón anómalo de marcas de tiempo, dejando sin cambios los vídeos normales y el comportamiento de audiodescripción que ya funcionaba.
2. Mejorado el ducking de la audiodescripción para obtener una mezcla más natural. El audio original ahora baja suavemente antes de que empiece la voz y vuelve de forma gradual a su nivel normal después de la descripción; además, las descripciones muy próximas mantienen un nivel de fondo estable, evitando continuas bajadas y subidas.
3. Corregido un problema que podía hacer fallar la exportación final de la audiodescripción con algunos archivos AVI y otras fuentes con audio 5.1/multicanal cuando la decodificación terminaba con un fotograma de audio intercalado incompleto. Sonarpad ahora completa de forma segura únicamente ese último fotograma parcial con las muestras de silencio estrictamente necesarias; los fotogramas ya completos y los archivos mono, estéreo o multicanal normales permanecen sin cambios.


Versión 0.9.3 – 2026-09-03

Voces SAPI5
1. Corregido un problema por el que algunas voces SAPI5 locales podían no hablar con el movimiento del cursor activado, durante la lectura con varias voces o al crear audiolibros/MP3. Sonarpad usa ahora una ruta de síntesis SAPI5 a archivo que funciona de forma fiable en Windows y que sigue permitiendo cancelar la síntesis, mientras que la reproducción directa normal permanece sin cambios.
2. Corregida la posición del cursor durante la lectura de diálogos con varias voces. Las etiquetas de voz insertadas automáticamente por Sonarpad para los diálogos ahora se tratan solo como metadatos de reproducción y ya no como caracteres del editor, evitando que tras F4 o F6 el cursor salte por delante del texto real. La lectura con una sola voz y las etiquetas <voice> escritas explícitamente en los documentos no cambian.

Audiodescripción con IA
1. Añadida la casilla “Mostrar clave API” inmediatamente después del campo de la clave API de Gemini. Está desactivada de forma predeterminada; al activarla muestra temporalmente la clave completa para comprobar que se haya pegado entera. Al volver a abrir la ventana, la clave aparece siempre oculta.

Pódcasts y Wikipedia
1. Después de guardar una grabación de pódcast, Sonarpad ahora pregunta si se desea abrir la carpeta que contiene el archivo guardado, igual que al guardar contenido de YouTube/streaming.
2. Al importar otro artículo de Wikipedia en un editor que ya contiene texto, el nuevo artículo ahora se añade al final en lugar de insertarse al principio. El cursor se coloca al comienzo del artículo recién importado.


Versión 0.9.2 – 2026-09-02

Audiodescripción con IA
1. Corregido un problema que podía hacer fallar la audiodescripción con IA durante la exportación final a MP3 en vídeos con audio multicanal, como 5.1. Sonarpad ahora convierte automáticamente el audio multicanal a estéreo solo cuando es necesario para codificar MP3, sin cambiar las exportaciones mono o estéreo.
2. Al iniciar Crear audiodescripción con IA con un vídeo que contiene varias pistas de audio, Sonarpad ahora pregunta qué pista se debe utilizar antes de empezar. El cuadro combinado accesible se puede cambiar con las flechas; Aceptar inicia la audiodescripción con la pista seleccionada, mientras que Cancelar cierra la ventana de audiodescripción y devuelve el foco al editor de Sonarpad.

YouTube y streaming
1. Corregido un problema por el que, al iniciar Crear audiodescripción con IA desde un vídeo situado en la página 2 o posteriores de una lista de reproducción o canal de YouTube, podía volver a abrirse la ventana de selección de YouTube y quitar el foco a la ventana de audiodescripción. Sonarpad ahora cierra correctamente el selector sin volver a las páginas anteriores.
Versión 0.9.1 – 2026-09-01

Descargas de YouTube
• Corregido un problema por el que las ventanas de progreso de las descargas de YouTube/streaming podían volver repetidamente al primer plano después de cambiar a otra aplicación con Alt+Tab. Las descargas ahora continúan en segundo plano sin robar el foco.
• Mejorada la accesibilidad del progreso de las descargas. Al volver a la ventana de progreso, los lectores de pantalla pueden leer el estado actual y el porcentaje. En las listas de reproducción, Sonarpad también indica el número del elemento actual, el total de elementos y el título.
• Corregidos falsos avisos de bloqueo del watchdog durante descargas y conversiones largas cuando la ventana de progreso seguía respondiendo.
• Se añadió un cuadro combinado Formato a las descargas de listas de reproducción. Desde la lista de vídeos, pulse Tab para elegir MP4, MP3, M4A, OPUS, OGG, WAV o FLAC antes de iniciar la descarga múltiple.
• Se reorganizó el guardado de medios en streaming. El formato y la calidad ahora se eligen al guardar, en lugar de hacerlo en la ventana inicial de búsqueda de streaming. “Guardar multimedia” abre un único diálogo de Formato y Calidad, y las descargas de listas de reproducción incluyen ambos cuadros combinados.

Audiodescripción con IA
• Se corrigió un problema que podía impedir el inicio de la audiodescripción con IA con algunos vídeos MKV. Sonarpad ahora gestiona de forma más fiable los vídeos con marcas de tiempo irregulares o ausentes.

Versión 0.9.0 – 2026-08-31

Audiodescripción con IA — nueva función principal
• Se añadió “Crear audiodescripción con IA” en Herramientas > Multimedia. Sonarpad analiza el audio para encontrar espacios sin diálogo, genera las descripciones con Gemini y utiliza los motores de voz ya disponibles, evitando hablar sobre los diálogos.
• Se mejoró la sincronización entre lo que ocurre en el vídeo y las descripciones, con controles automáticos sobre los tiempos generados por Gemini.
• “Activar pausas extendidas” está desmarcada de forma predeterminada. Puede activarse en contenidos con mucho diálogo o poco espacio disponible para permitir descripciones más largas.
• Sonarpad puede intentar reconocer a los personajes y usar sus nombres. Los catálogos de personajes pueden mantenerse entre episodios de una serie para mejorar la continuidad.
• Es posible guardar el proyecto, modificar después las descripciones y volver a exportar sin tener que regenerarlo todo con Gemini.
• Si el proceso se interrumpe, Sonarpad conserva el progreso y permite continuar la audiodescripción. Si se agota la cuota de Gemini, se puede esperar, cambiar de modelo o detenerse sin perder el trabajo completado.
• La ventana permite elegir idioma, nivel de detalle, modelo Gemini, motor y voz, y recuerda las preferencias utilizadas.
• El módulo está disponible en los 17 idiomas de Sonarpad. Durante la generación la interfaz muestra solo el progreso, el estado actual y Cancelar; al terminar, el MP3 puede abrirse directamente en el reproductor interno.

Libros electrónicos y documentos
• Se añadió la importación de Kindle sin DRM en formatos MOBI, AZW y AZW3, con texto y capítulos disponibles en el editor y en el índice.
• Se añadió soporte para DAISY 2.02 y DAISY 3. Los audiolibros DAISY usan el reproductor interno de Sonarpad y respetan la navegación y los límites de los capítulos.
• Kindle y DAISY se importan sin sobrescribir el archivo original; los Kindle protegidos con DRM se rechazan explícitamente.
• Se corrigió “Guardar como” para EPUB: al elegir TXT u otro formato se usa ahora la extensión seleccionada y el EPUB original permanece asociado al documento abierto.

RSS y artículos
• Se añadió la selección múltiple de artículos RSS para eliminar varios en una sola operación.
• Los RSS admiten ahora carpetas reales que se conservan durante la importación y exportación OPML, incluidas las carpetas vacías.
• Los feeds pueden reordenarse dentro de la carpeta actual con Mover arriba, Mover abajo, Mover al principio, Mover al final y Mover a la posición.

Accesibilidad, guías e interfaz
• Las guías de Sonarpad se han reorganizado con un índice y se ha añadido una guía completa de Audiodescripción con IA.
• Se corrigió un problema de la traducción alemana que podía impedir que aparecieran Abrir, Guardar como y otros cuadros de selección de archivos.

Voces e idiomas
• El catálogo descargable de Google TTS pasa de 104 a 156 paquetes y de 53 a 81 variantes de idioma.
• Se añadieron nuevos paquetes de Google TTS y nombres localizados para más idiomas en toda la interfaz.

Versión 0.8.4 – 2026-07-24

Edición de documentos EPUB
• Sonarpad ahora no solo puede abrir documentos EPUB, sino también modificarlos y volver a guardarlos en formato EPUB, conservando el formato original, el índice, las notas al pie, las imágenes, las hojas de estilo, los metadatos y los enlaces internos.
• El formato EPUB está disponible en «Guardar como» para los documentos abiertos desde un EPUB. Al guardar, solo se actualiza el texto modificado y se mantiene intacta la estructura del libro.

Fiabilidad de los audiolibros
• Corregido un problema intermitente por el que, después de cinco intentos fallidos de Google TTS, una unidad de síntesis se descartaba silenciosamente y podía faltar parte del texto en el audiolibro final.
• Las unidades de Google se vuelven a intentar hasta que funcionan o hasta que el usuario cancela. El inicio de los procesos se escalona para reducir conflictos temporales con Chrome y los archivos; además, Sonarpad detiene la creación en lugar de guardar un audiolibro al que le falte un segmento.
• Los audiolibros con Edge ahora reintentan sin un límite fijo los errores temporales de red, WebSocket, tiempo de espera, limitación del servicio y audio no válido hasta que la síntesis finaliza o el usuario cancela, también con voces mixtas y división por tiempo. SAPI4 y SAPI5 conservan reintentos adaptativos y limitados; si un segmento sigue fallando, Sonarpad detiene el proceso sin guardar un audiolibro incompleto.

Navegación de las bibliotecas digitales
• Los resultados de LibriVox, Internet Archive y Project Gutenberg ahora usan una navegación por páginas como YouTube: «Ir a los resultados anteriores» aparece al principio de la lista e «Ir a los siguientes resultados» al final.
• Corregidas las transiciones del foco en LibriVox: al abrir un libro o un capítulo, el foco de NVDA ya no pasa al editor principal antes de abrirse la lista siguiente o el reproductor.
• Añadida una protección del foco durante las búsquedas y la carga de libros de LibriVox: una ventana de carga traducida permanece en primer plano durante toda la solicitud, evitando que el foco de NVDA pase al símbolo del sistema, Windows Terminal u otra aplicación.

Descarga de listas de reproducción de YouTube
• Añadido a las listas de reproducción de YouTube un comando accesible de selección múltiple que permite elegir qué vídeos descargar sin modificar el comando «Guardar multimedia» del elemento que se está reproduciendo.
• Los elementos seleccionados se descargan de uno en uno con el formato y la calidad elegidos al abrir la lista, reciben nombres numerados que conservan el orden original y se guardan en una carpeta propia dentro de la carpeta Multimedia configurada.
• La ventana incluye «Seleccionar todo» y «Deseleccionar todo», anuncia cuántos elementos están seleccionados, permite cancelar conservando los archivos ya terminados e informa claramente de los elementos que no pudieron descargarse.
• Los elementos de la lista de reproducción son ahora casillas de verificación nativas: los lectores de pantalla anuncian automáticamente el título, el tipo de control y el estado marcado o desmarcado, sin añadir palabras al título visible ni utilizar anuncios de voz forzados.

Versión 0.8.3 – 2026-07-23

Modo oscuro
• Añadido un modo oscuro que puede activarse desde el menú Ver y se guarda en las preferencias.
• El tema oscuro se aplica al editor, los menús, las ventanas secundarias y los controles principales, adaptando los colores del texto para mantener la legibilidad y la accesibilidad.

Idioma alemán
• Añadido el alemán como idioma completo de la interfaz, seleccionable desde Opciones.
• Noticias y RSS, corrector ortográfico, calendario y todas las citas, donaciones, guía y registro de cambios están disponibles íntegramente en alemán.

Portugués de Brasil y Google News
• Añadido el portugués de Brasil como idioma completo de la interfaz, separado del portugués de Portugal y seleccionable desde Opciones.
• La interfaz, el calendario y todas las citas, el corrector ortográfico, las donaciones, la guía y el registro de cambios están disponibles íntegramente en portugués de Brasil.
• Google News admite ahora la localización de Brasil, las categorías brasileñas y fuentes RSS brasileñas predeterminadas independientes.
• Cuando el canal las proporciona, las fuentes de Google News relacionadas con la misma noticia se muestran como elementos secundarios accesibles en el árbol.

LibriVox
• Se ha optimizado la búsqueda de LibriVox para evitar solicitudes excesivas al servicio y bloqueos de la interfaz. Se eliminaron los recorridos extensos del catálogo, se redujeron los intentos y se introdujeron tiempos de espera más breves.

Síntesis de voz
• Las secuencias de tres o más puntos ahora se normalizan antes de la lectura, evitando que algunas voces pronuncien «punto punto» o generen segmentos formados únicamente por signos de puntuación.

Artículos relacionados de Google Noticias
• Para cada noticia, cuando están disponibles, ahora se muestran artículos relacionados, es decir, otros artículos que tratan la misma noticia. Para leerlos, basta con expandir el artículo principal cuando Sonarpad indique que hay artículos relacionados disponibles. Quien no quiera expandir esta sección solo tiene que pulsar Intro sobre el artículo principal y leer la noticia como siempre.
• Los artículos relacionados ahora utilizan el mismo sistema de leído/no leído que los artículos principales, incluidos los anuncios accesibles, la fecha y la hora, el guardado del estado y su conservación tras actualizar las fuentes o reiniciar Sonarpad.

Anuncios en las partes de los audiolibros
• Se añadió a las opciones de audio el cuadro combinado «Anuncio al inicio de cada parte». En los audiolibros divididos en varios archivos, cada parte puede comenzar sin anuncio, con el título del libro, el título y el número de parte, el nombre del archivo o el nombre del archivo y el número de parte.

Versión 0.8.2 – 2026-07-17

Bibliotecas digitales y audiolibros
• Añadido Project Gutenberg, con búsqueda por título o autor y selección de idioma.
• Los libros EPUB de Project Gutenberg se descargan en Documentos\Sonarpad\Documents; al finalizar, Sonarpad pregunta si se desea abrir inmediatamente el libro en el editor.
• Añadido Internet Archive para buscar y escuchar colecciones de audio, incluidas emisiones de radio antiguas, discursos y música en directo.
• Añadido LibriVox para buscar audiolibros por título o autor y reproducir directamente sus capítulos con el mismo reproductor utilizado para los pódcast.
• Las tres nuevas funciones están disponibles en el menú Herramientas y, cuando está activada la agrupación de menús, en la sección Lectura.

Transcripciones de audio largas
• Corregida la transcripción de archivos de audio largos: el audio se divide ahora automáticamente en partes de 15 minutos, se transcribe una parte cada vez y después se vuelve a unir, evitando los errores que podían producirse con grabaciones de larga duración.

YouTube
• Las acciones más útiles que antes solo estaban disponibles después de abrir un vídeo de YouTube y acceder al menú Reproducción ahora también están disponibles directamente en el menú contextual del mismo vídeo, como «Transcribir audio actual», «Crear audiodescripción con IA» y «Guardar medio», para facilitar su uso.
• Añadida la opción «Copiar enlace», disponible también con Ctrl+C, para copiar al portapapeles la URL del vídeo, la lista de reproducción o el canal de YouTube seleccionado.

Versión 0.8.1 – 2026-07-16

Síntesis de voz de Google
• Corregido el inicio de Google TTS en sistemas Windows donde las conexiones aceptadas por el servidor interno del navegador heredaban el modo de socket no bloqueante, provocando el error 10035 e impidiendo que hablaran las voces descargadas.
• Sonarpad espera ahora a que el motor WASM de Chrome o Edge esté completamente cargado antes de la vista previa de voz o de la lectura con F5, evitando el error “Chrome WASM TTS engine was not loaded”.
• El navegador oculto desactiva la traducción de páginas y la accesibilidad del renderizador para evitar anuncios como “Traducir página” e interferencias con los comandos de lectura.
• El panel «Voces en el editor» muestra ahora el botón «Gestionar voces de Google...» cuando se selecciona el motor Google y actualiza inmediatamente la lista de voces instaladas al cerrar el gestor.
• Los avisos de dependencias mostrados al eliminar paquetes de voz de Google ahora están traducidos a todos los idiomas de la interfaz.

Experiencia de actualización
• Después de una actualización automática, la ventana de finalización con el registro de cambios se abre tras restaurar el foco inicial y permanece en primer plano, en lugar de aparecer solo al pulsar Tab.

Documentos PDF
• Corregidos los PDF cuyo texto incrustado contenía caracteres NUL y se truncaba en la primera aparición al cargarse en el editor.
• Si pdf-extract devuelve caracteres NUL incrustados, Sonarpad vuelve a intentarlo con PDFium; cualquier NUL restante se elimina antes de enviar el texto a los controles de Windows, conservando el resto del documento.

Accesibilidad de los menús
• Se eliminó el cálculo de mnemónicas durante la ejecución: las teclas de acceso están ahora escritas explícitamente en cada una de las 15 traducciones de la interfaz y permanecen idénticas en cada inicio.
• Se revisaron todas las entradas estables de los menús principales y submenús, incluidos Reproducción, las fuentes, Guardar imagen y Mostrar índice EPUB; las mnemónicas ausentes o duplicadas entre elementos del mismo nivel se corrigieron directamente en las traducciones.
• Las pruebas automáticas ahora solo validan las traducciones y fallan si falta una mnemónica, no es válida o está duplicada; ya no modifican las etiquetas durante la ejecución.
• En menús excepcionalmente grandes, cuando el texto traducido no ofrece suficientes caracteres distintos, se muestra una tecla de acceso numérica explícita con el formato estándar de Windows «(&1)».

Versión 0.8.0 – 2026-07-15

Diccionario en línea
• Se añadió el alemán al diccionario en línea Wiktionary.
• Las definiciones y los sinónimos en alemán ahora se reconocen correctamente según la estructura específica del Wiktionary alemán.

Fiabilidad de los audiolibros SAPI5
• La creación de audiolibros SAPI5 sigue utilizando hasta 12 trabajadores en paralelo cuando la voz seleccionada genera resultados fiables.
• Cada parte se comprueba mediante el tamaño del archivo, la duración estimada y una comparación prudente con el texto asignado.
• Las partes ausentes o sospechosas se regeneran automáticamente reduciendo progresivamente la concurrencia: 12, 8, 6, 4, 2 y finalmente 1 trabajador. Solo se repiten las partes problemáticas.
• El límite fiable se recuerda por separado para cada voz SAPI5, sin ralentizar las voces que funcionan correctamente con 12 trabajadores.
• Una comprobación final evita aceptar silenciosamente un MP3 mucho más corto que las partes generadas.
• Los detalles se guardan en `sapi5_audiobook_diagnostic.log`.
• Cada unidad de síntesis SAPI5 se ejecuta ahora en un proceso Sonarpad separado y oculto. Si una voz de terceros falla, solo se cierra ese trabajador y la aplicación principal permanece abierta.
• Durante la misma creación del audiolibro, las partes no completadas se reintentan inmediatamente con el siguiente nivel inferior de concurrencia; las partes ya validadas se conservan.
• La recuperación en el siguiente inicio permanece como protección adicional solo si se interrumpe la aplicación principal o el equipo.

Procesos de audiolibros SAPI4
• Ahora se respeta el número de procesos SAPI4 elegido por el usuario, hasta un máximo técnico de 64; se eliminó el límite oculto anterior de 16.
• El número efectivo solo se reduce cuando el audiolibro contiene menos unidades de trabajo que las solicitadas.
• Si uno o más procesos del puente SAPI4 fallan, se conservan las partes completadas y solo las unidades fallidas se reintentan automáticamente con una concurrencia progresivamente menor.
• Sonarpad comprueba ahora el código de salida del puente SAPI4 y rechaza las partes de audio vacías o no válidas.

Configuración del proxy
• Se añadió un campo independiente para el puerto del proxy en la configuración de red.
• El puerto puede escribirse por separado de la dirección, se valida entre 1 y 65535 y sustituye correctamente cualquier puerto ya presente en la URL.

Búsqueda de radio por idioma y país
• Los filtros Idioma y País se actualizan ahora con todas las opciones disponibles en el catálogo de Radio Browser y ya no están limitados a una lista fija.
• Los nombres de idioma se reconocen ahora aunque Radio Browser los proporcione en otro alfabeto, con su nombre nativo, como abreviaturas o como combinaciones de varios idiomas, y se muestran traducidos al idioma actual de la interfaz. Se descartan los valores que no representan idiomas reales, como números, géneros musicales, países o etiquetas genéricas.
• El catálogo se actualiza en segundo plano y conserva una lista alternativa utilizable cuando Radio Browser no está disponible.
• Las entradas de idioma de Radio Browser que quedan idénticas después de traducirse se combinan ahora en un único elemento de la lista, evitando pasos silenciosos con los lectores de pantalla.

Mejora principal: sincronización entre la lectura y el cursor
• La sincronización entre la lectura por voz y el desplazamiento del cursor se ha mejorado de forma significativa para todos los motores de voz compatibles.
• Cuando está activada la opción “Mover cursor durante la lectura”, Sonarpad utiliza ahora un sistema de avance común para Microsoft Edge Neural, Google TTS, SAPI4, SAPI5 y OneCore.
• El cursor sigue con mayor precisión el texto que se está pronunciando, con una división más coherente de frases y fragmentos.
• Se han reducido notablemente los adelantos, retrasos, saltos irregulares y diferencias entre motores de voz.
• La posición correcta se conserva mejor después de pausar, reanudar, buscar en el documento o cambiar el motor de voz.

Grabación de podcast en archivos separados
• Añadida la opción “Guardar el micrófono y el audio del sistema o de las aplicaciones en archivos separados”.
• Al grabar juntos el micrófono y otra fuente, Sonarpad puede crear un archivo solo con el micrófono y otro con el audio del sistema, de una aplicación o de las aplicaciones seleccionadas.
• La separación está disponible tanto en MP3 como en WAV.
• Si la opción está desactivada, se sigue creando un único archivo mezclado.
• Los archivos separados facilitan el ajuste de volumen, la eliminación de ruido y la edición posterior de podcasts, entrevistas y tutoriales.

Grabaciones de radio programadas
• Ahora es posible programar grabaciones de radio con antelación.
• Se pueden elegir la emisora, el día, la hora y los minutos de inicio y la duración.
• Está disponible una duración personalizada de 1 a 1.440 minutos.
• Las grabaciones pueden ejecutarse una vez, cada día o cada semana.
• La ventana muestra con mayor claridad las grabaciones activas y programadas, la fecha y hora previstas, la duración y el tiempo restante.
• Se puede utilizar el Programador de tareas de Windows para iniciar automáticamente la grabación aunque Sonarpad no esté abierto.

Calendario
• Añadido un calendario completo y accesible mediante teclado.
• Permite consultar días anteriores y siguientes, volver rápidamente a hoy y conocer fiestas y efemérides.
• Añadidos el santo y la cita del día, que se pueden leer, escuchar o copiar.
• Los recordatorios se pueden crear, modificar, eliminar, posponer y marcar como completados.
• Los avisos pueden mostrarse a la hora exacta o con antelación y funcionar mediante la programación de Windows incluso con Sonarpad cerrado.

Tiempo
• Añadida una sección de previsión meteorológica.
• Se puede buscar una ciudad y recuperar rápidamente las localidades consultadas recientemente.
• Incluye situación actual, temperatura, valores mínimo y máximo, humedad, probabilidad de precipitación y previsión para los días siguientes.
• Se puede elegir Celsius, Fahrenheit o selección automática.

Películas en cartelera
• Añadida una sección para consultar películas actualmente en los cines y próximos estrenos.
• Incluye búsqueda por título, argumento, fecha de estreno y reproducción del tráiler.

Síntesis de voz de Google
• Integrado Google TTS para leer documentos y crear audiolibros.
• Añadido un gestor para mostrar las voces, filtrarlas por idioma, descargarlas y eliminar las que ya no sean necesarias.
• Se pueden ajustar velocidad, volumen y tono.
• El tono de las voces Google Natural se aplica directamente mediante el motor para obtener un resultado más natural y estable.
• Mejoradas la rapidez y la fiabilidad de Google TTS, adaptando los límites de síntesis a la velocidad seleccionada.
• Reducidos los tiempos de espera innecesarios y mejorada la gestión de errores e interrupciones.

Índice de documentos EPUB
• Sonarpad reconoce ahora el índice incorporado en los libros EPUB.
• Su presencia se anuncia y puede abrirse desde el menú Ver.
• Los capítulos y subcapítulos se muestran de forma jerárquica.
• Al pulsar Intro se accede inmediatamente al punto seleccionado.

Noticias y fuentes RSS
• Ampliada la sección Noticias con nuevas herramientas de búsqueda y organización.
• Añadida la selección del idioma de las noticias.
• Se puede buscar dentro de las fuentes RSS y consultar noticias de la propia ciudad.
• Las fuentes compartidas por la comunidad se pueden explorar, añadir a la colección personal y enviar a la comunidad Sonarpad.

Grabación de podcast
• Se puede grabar solo el micrófono, todo el audio del sistema, una aplicación, varias aplicaciones seleccionadas o el micrófono y las aplicaciones al mismo tiempo.
• Es posible elegir el dispositivo y la fuente, ajustar por separado los volúmenes y controlar los niveles en tiempo real.
• Añadidas pausa y reanudación, salida MP3 o WAV, selección del bitrate MP3 y carpeta de destino.
• El equipo puede mantenerse activo durante la grabación.

Radio
• La sección Radio se ha reorganizado profundamente.
• Las emisoras se pueden buscar por nombre o texto libre, idioma, país, ciudad, género musical o categoría.
• Mejorada la gestión de favoritos y añadido el restablecimiento rápido de todos los filtros.
• Se pueden enviar emisoras a la comunidad Sonarpad.
• Añadidas la grabación en directo, la modalidad “Grabar y reproducir”, la lista de grabaciones y su gestión y eliminación.
• Las grabaciones de radio se guardan en una carpeta propia dentro del directorio general de grabaciones.

Reproducción multimedia
• Mejorada de forma considerable la estabilidad del reproductor multimedia.
• Corregido un problema que podía bloquear mpv y mejorada la comunicación con el reproductor.
• Mejorada la apertura de distintos tipos de archivos multimedia.
• Sonarpad recuerda ahora el volumen utilizado durante la reproducción.
• Mejorada la gestión de flujos y grabaciones.
• Corregida la apertura de archivos desde Windows mediante doble clic o “Abrir con”.

Documentos PDF
• Añadido el reconocimiento de campos de formulario en los PDF.
• Sonarpad puede localizar campos rellenables, presentarlos de forma textual accesible, permitir su modificación y guardar los datos en el PDF.
• Corregido el cálculo de la posición del cursor durante la lectura, especialmente con caracteres multibyte y estructuras complejas.

Accesibilidad y teclado
• Mejorado el funcionamiento de los comandos normales de edición en todo el programa.
• Copiar, cortar, pegar, seleccionar todo, deshacer y rehacer se envían correctamente al campo que tiene el foco, incluso en ventanas secundarias y cuadros de diálogo.
• Corregido un problema de actualización de las pantallas Braille.
• Mejorada la gestión del foco y corregida la selección de idioma en Wikipedia.
• Añadida la posibilidad de agrupar por categoría las funciones del menú Herramientas.
• Añadidas acciones configurables para abrir rápidamente Calendario, Tiempo y Películas en cartelera.

Audiolibros
• Mejorada la creación de audiolibros cuando hay cuadros de diálogo o ventanas modales abiertos.
• La gestión del progreso es más robusta e ignora actualizaciones de audio obsoletas.
• Google TTS también puede utilizarse para crear audiolibros con control de velocidad, volumen y tono.

Inteligencia artificial
• Actualizado el modelo Gemini predeterminado a `gemini-3.5-flash`.

Correcciones generales
• Corregidos varios bloqueos durante la reproducción con mpv.
• Corregida la apertura de algunos archivos de audio y vídeo.
• Mejorada la gestión de los comandos enviados al reproductor.
• Corregida la restauración del cursor durante la lectura.
• Mejorada la estabilidad de la creación de audiolibros.
• Mejorada la gestión general de multimedia, RSS, radio y EPUB.

Versión 0.7.1 – 2026-05-13

Novedades y mejoras
• Creado el sitio web oficial sonarpad.com, un nuevo punto de referencia para seguir las últimas novedades, descargar la última versión del programa, leer los comentarios de los visitantes y, en el futuro, escuchar también todos los podcasts de Sonarpad. En el menú Ayuda también se ha añadido la opción “Visitar sonarpad.com”, para abrir rápidamente el sitio web oficial.
• Corregido el problema por el que los archivos con acentos o caracteres especiales daban error al iniciar la transcripción de voz.
• A partir de ahora, en el menú Ver, elementos como Ajuste automático de línea y Mostrar vídeo durante la reproducción aparecerán siempre con el estado correcto, activados o desactivados.
• Mejorada la búsqueda en YouTube, permitiendo volver con Esc a la página o pantalla anterior.
• Añadida una comprobación preliminar para verificar si un vídeo se puede reproducir. También se ha mejorado la reproducción: Sonarpad ahora puede reproducir vídeos o listas marcadas como mix, que antes no se reproducían.
• Mejorada la gestión de los marcadores automáticos. Antes, si la opción Marcadores automáticos estaba activada y luego se desactivaba, esos marcadores permanecían; ahora el programa los ignora correctamente hasta que la opción se vuelva a activar. Además, al llegar al final de un archivo multimedia, el marcador se elimina automáticamente.
• Mejorada la gestión de etiquetas con los diálogos activos. Ahora Sonarpad gestiona correctamente ambas funciones, permitiendo insertar etiquetas aunque la opción de diálogos esté activa.
• Mejoradas las opciones de voz, separando claramente cada motor para que el ajuste sea más preciso. Los perfiles de voz conservan correctamente las opciones de cada motor individual: Edge, Sapi5 y Sapi4.
• Añadida una etiqueta para insertar pausas, directamente desde las opciones o desde el panel de voces pulsando Tab desde el editor. Las opciones son: 250 ms, 500 ms, 1 segundo, 2 segundos o duración personalizada.
• Corregido el comportamiento al reproducir un vídeo de YouTube e iniciar la transcripción. Ahora, al volver con Alt+Tab, el foco estará correctamente en el botón Cancelar de la transcripción en curso.
• Las transcripciones ahora se guardan automáticamente al finalizar el proceso.
• Mejorada la importación desde Wikipedia. Se puede elegir leer solo una sección y luego, desde el artículo, pulsar Esc para volver a la búsqueda, o importar todo el artículo. También se puede elegir el idioma de Wikipedia que se desea consultar.
• Añadida una sección de radios de todo el mundo, donde se podrá buscar una radio por país, idioma y género. También se podrán añadir radios locales a la base de datos de Sonarpad, para que otros usuarios puedan escucharlas. También es posible añadir una radio a favoritos.
• Añadida una sección de rutas para calcular recorridos eligiendo el medio: a pie, en bicicleta, en coche o en silla de ruedas. Se puede elegir si calcular la ruta más corta o la más rápida y si mostrar los municipios atravesados. Una vez importada la ruta, también se podrá guardar el mapa visual desde el menú Archivo, Guardar imagen.
• Añadida la opción Imprimir en el menú Archivo. Sonarpad imprimirá los archivos TXT usando el propio programa y usará el programa asociado para otros archivos, como DOCX, PDF y similares, para conservar al máximo el diseño original.
• Integrado en Sonarpad un servicio de traducción para cada documento, accesible desde el menú contextual del editor. El usuario podrá usar sin introducir ninguna clave API los servicios gratuitos DeepL y Google Translate; introduciendo una clave API de Gemini, podrá traducir usando Gemini.
• En el menú de traducción, el usuario podrá elegir el idioma de destino. El menú se reordena automáticamente: si un usuario elige primero inglés, luego francés y luego italiano, estas tres opciones aparecerán arriba en el menú de idiomas.
• Si el usuario introduce su clave API de Gemini, también podrá acceder a la función Resumir texto, disponible siempre en el menú contextual, para resumir cualquier artículo.
• Añadido en el menú Reproducir, visible al reproducir un archivo multimedia, un menú para dividir el medio actual. Funciona con MP3, MP4 y otros formatos, dividiendo por número de partes o según la duración de cada parte.

Versión 0.7.0 – 2026-04-25

Novedades
• Se añadió compatibilidad con el reproductor mpv para la reproducción en streaming. Los vídeos de YouTube y de sitios compatibles ahora se reproducen al instante; si el usuario decide conservarlos, se descargan como antes. Si se inicia la transcripción de contenido en streaming, primero se descarga y luego se transcribe. El reproductor mpv también se utiliza para abrir vídeos locales y gestionar subtítulos, garantizando una mayor compatibilidad con numerosos formatos que antes no se gestionaban correctamente.
• Mejorada la grabación de podcasts del audio del sistema: ahora es posible elegir si se quiere grabar todo el audio del sistema, una sola aplicación o varias aplicaciones al mismo tiempo. Esta opción está integrada con la grabación normal, por lo que sigue siendo posible activar o desactivar el micrófono por separado.
• Se añadió el idioma hindi. Interfaz traducida y añadidos RSS, registro de cambios y guía de Sonarpad.
• Se añadió una opción en la pestaña Editor para mover siempre el cursor al inicio de la línea al usar las flechas arriba y abajo.
• Se añadió una opción en el menú "Convertir audio" para convertir audio a M4B.

Correcciones
• En los comentarios de YouTube abiertos desde "Reproducir audio en streaming...", Sonarpad ahora carga inicialmente solo los primeros 50 comentarios principales, incluyendo siempre todas las respuestas de esos comentarios, y añade al final una opción para cargar todos los comentarios bajo demanda.
• Los marcadores ahora se muestran y se gestionan según su posición tanto en documentos de texto como en archivos multimedia, en lugar de seguir el orden de creación. Si ya existe un marcador en la misma posición, ya no se vuelve a añadir.
• Se ha añadido una opción en el menú Marcadores que, si se activa, permite gestionar los marcadores automáticamente. Al reproducir un archivo local o en streaming y cerrarlo, Sonarpad establece automáticamente un marcador según la posición alcanzada y, al volver a abrir el archivo, reanuda desde ese punto. Lo mismo ocurre con los archivos de texto: si se abre un texto y se mueve el cursor, Sonarpad recordará esa posición al cerrarlo; si se inicia la lectura, se guardará la última frase leída y la lectura continuará exactamente desde ahí.
• Se ha añadido al menú Ver una opción para mostrar el renderizado de vídeo para archivos locales o en streaming. El contenido de vídeo se muestra en una ventana ampliada, donde todos los controles permanecen ocultos salvo que se pulse la tecla Alt o se mueva el ratón hacia la parte superior de la ventana. De este modo, los usuarios con baja visión deberían disponer de un contenido más grande y más fácil de utilizar.

Versión 0.6.9 – 2026-04-08

Correcciones
• Se ha mejorado la experiencia de Buscar en archivos: al abrir Examinar carpeta, el foco va directamente a la lista de carpetas; al abrir un resultado con Intro, todos los comandos de teclado siguen funcionando; al pulsar Esc se vuelve al resultado seleccionado anteriormente; y al regresar con Alt+Tab, el foco vuelve al campo de búsqueda o a la lista de resultados si estaba abierta.
• F5 siempre iniciaba la lectura desde el principio. Ahora se ha corregido y la lectura comienza desde la posición actual del cursor, manteniendo `Ctrl+F5` y `Shift+F5` para ir a la frase anterior o siguiente.
• Después de usar Ir a la línea, al pulsar Esc el foco podía salir de Sonarpad. Ahora vuelve correctamente al editor.
• La opción `Ajuste de línea` ahora se aplica inmediatamente también a los documentos ya abiertos, sin necesidad de reabrir el archivo.

Versión 0.6.8 – 2026-04-07

Novedades
• Añadido un nuevo elemento en el menú Reproducir que permite transcribir cualquier archivo de audio o vídeo con Whisper. En Opciones hay una nueva sección llamada «IA y transcripción», donde se puede elegir el modelo, habilitar la compatibilidad opcional con CUDA para tarjetas gráficas NVIDIA, mantener el idioma original y activar o desactivar las marcas de tiempo.
• Añadida en el menú Reproducir la nueva acción `Transcribir carpeta actual`, que transcribe todos los archivos de audio compatibles de la carpeta del medio abierto y los une en un único documento, con ventana de progreso dedicada, indicación del archivo actual y posibilidad de cancelar. También puede iniciarse con `Alt+Shift+C`.
• Añadida la posibilidad de usar el dictado por voz sin conexión, con el mismo funcionamiento que la transcripción de audio. De forma predeterminada, se pulsa `Ctrl+Shift+Espacio` para iniciar el dictado y se vuelve a pulsar el mismo atajo para detenerlo; el atajo puede personalizarse en Opciones. A partir de la segunda activación, el dictado es más rápido porque el motor queda listo en memoria; en los PC con menos de 4 GB de RAM esta precarga y reutilización se desactivan automáticamente.
• Añadida en las Opciones del editor una nueva configuración, desactivada por defecto, que hace que `Esc` cierre la ventana del editor.
• La búsqueda de podcasts ahora usa `iTunes + Spreaker` por defecto, con filtrado de resultados duplicados cuando el mismo podcast aparece en ambas plataformas.
• Mejorada la búsqueda y exploración de podcasts Apple: la búsqueda de podcasts, la navegación por categorías y los top podcasts por categoría ahora usan el país seleccionado para el directorio de podcasts. En Opciones > RSS / Podcast se puede dejar en `Automático` para usar el país del sistema o elegir manualmente otro país.
• Se aumentó el límite de resultados para las categorías de podcasts de Apple. La primera apertura sigue cargando los primeros 50 resultados como antes; si eliges `Cargar más resultados`, Sonarpad carga hasta 200 resultados en total (límite impuesto por Apple) y permite navegar por las páginas siguientes con una experiencia más fluida.
• Sonarpad ya está disponible también en Mac, aunque con un conjunto de funciones parcial. Enlace del proyecto: https://github.com/Ambro86/Sonarpad-Mac

Mejoras
• Se añadieron más de 50 países seleccionables para el directorio de podcasts, de modo que ahora se puede elegir entre muchos más catálogos nacionales.
• "Reproducir audio en streaming..." ahora también permite buscar en YouTube escribiendo cualquier texto o pegar el enlace de un canal o una lista de reproducción de YouTube para mostrar sus resultados.
• Se mejoró la visualización de los resultados en "Reproducir audio en streaming...": las entradas de YouTube ahora incluyen título, duración, canal y visualizaciones en un formato más claro.
• "Reproducir audio en streaming..." ahora también admite los comentarios de YouTube: se pueden abrir desde el menú contextual, leer las respuestas y expandir los hilos de comentarios con la Flecha derecha.
• Se añadieron favoritos de YouTube para canales y listas de reproducción en "Reproducir audio en streaming...": pueden añadirse desde los resultados mediante el menú contextual, abrirse directamente desde la lista Favoritos accesible con Tab justo después del campo URL/consulta de YouTube y eliminarse más tarde desde esa misma lista también con el menú contextual. En los resultados de búsqueda de YouTube, el menú contextual solo está disponible para canales y listas de reproducción.
• "Reproducir audio en streaming..." ahora puede pedir credenciales cuando un sitio requiere iniciar sesión. El usuario puede introducirlas, guardarlas para ese sitio y gestionar después las credenciales guardadas en Opciones > Audio.
• Mejorado el enfoque durante "Reproducir audio en streaming...", para que la ventana de progreso se mantenga más estable durante la descarga y la conversión.
• Añadidas dos nuevas acciones de lectura en el menú Voz: `Frase anterior` y `Siguiente frase`, con atajos configurables para saltar durante la lectura del texto.
• El atajo predeterminado de `Ejecutar archivo con intérprete` ahora es `Ctrl+Shift+F5`, para que `Shift+F5` pueda usarse por defecto para `Frase anterior`.
• Añadida la gestión de perfiles de voz en Opciones > Voz: se pueden añadir, renombrar y eliminar perfiles.
• Ampliadas en Opciones > Audio las opciones del intervalo de rebobinado durante la reproducción, con nuevos valores desde 1 segundo hasta 2 horas.
• Añadida la traducción rusa gracias a Dmitriy.
• Añadida en Opciones > Audio una nueva opción para elegir el formato del nombre de las partes del audiolibro: `Título + número`, `Solo número` o `Número + título`.
• Añadida la acción del menú contextual de artículos RSS para añadir un artículo a favoritos.
• La fuente RSS "Favoritos" puede eliminarse y se recrea automáticamente al añadir un nuevo artículo a favoritos.
• Añadidos atajos de teclado RSS para mover las fuentes arriba/abajo: `Ctrl+Shift+Flecha arriba` y `Ctrl+Shift+Flecha abajo`.
• Mejorada la ventana RSS con una vista previa integrada del artículo, para consultar el texto directamente allí y alcanzarlo rápidamente con Tab antes de abrir el artículo completo en el editor.
• Añadida en RSS una entrada explícita «Cargar más noticias» al final de las fuentes cuando hay más elementos disponibles; al pulsar Intro se carga el siguiente bloque y el foco se mueve al primer artículo nuevo.
• En el diccionario de voz, al añadir o editar una sustitución, ahora hay una casilla «Distinguir mayúsculas y minúsculas» para decidir si cada sustitución debe respetar o ignorar el uso de mayúsculas.
Correcciones
• "Reproducir audio en streaming..." ahora respeta el límite de caché de podcasts ya configurado en Opciones, y ese mismo límite también se aplica a la reproducción de audiodescripciones.
• Corregida la importación desde Wikipedia, que en algunas páginas no importaba correctamente las citas presentes en el texto.
• Mejorado el parser de páginas web: en algunas páginas WordPress no se incluían los elementos de listas ni algunos títulos de sección.
• Ahora, al usar «Ir a la línea», el campo se rellena automáticamente con la línea actual.
• Corregida la exportación OPML de podcasts y RSS, que ahora genera archivos aceptados por iTunes.
• Corregida la transcripción de archivos multimedia: ahora, al cerrar con Alt+F4 el documento generado, Sonarpad pregunta si se quiere guardar el archivo y propone el nombre correcto basándose en el nombre del archivo transcrito, en lugar de la primera línea del texto.
• Añadidos mensajes de confirmación localizados para la correcta importación y exportación OPML de fuentes RSS y podcasts.
• Corregido un problema por el que, en "Reproducir audio en streaming...", al escribir un texto de búsqueda y seleccionar un canal de YouTube en los resultados, el programa podía parecer bloqueado en lugar de abrir los vídeos del canal.
• Corregido un error por el que la lista de archivos abiertos se mostraba en el menú Ayuda en lugar del menú Ventana.
• Corregido un caso límite de streaming en el que la reproducción podía iniciarse pero la ventana “Descargando streaming” quedaba abierta cuando el archivo descargado ya coincidía con el formato de destino.
• Corregido el comportamiento de conversión en streaming MP3: cuando el stream ya es MP3 y el usuario elige un bitrate MP3 explícito (por ejemplo 128 kbps), Sonarpad ahora recodifica al bitrate seleccionado en lugar de omitir la conversión.
• Corregido el atajo `Alt+Shift+L`: ahora abre correctamente la lista de capítulos durante la reproducción.
• Corregido el atajo `Alt+Shift+T`: ahora inicia correctamente «Transcribir audio actual» en lugar de abrir el menú Herramientas.
• Si ya se está reproduciendo un audio, al iniciar la transcripción Sonarpad ahora pone ese audio en pausa automáticamente antes de comenzar.
• Corregido un problema por el que, al importar un artículo desde Wikipedia, la importación podía completarse pero el texto del artículo no se mostraba en pantalla.
• Añadido soporte para capítulos de podcast incrustados en archivos multimedia locales (por ejemplo, metadatos de capítulos MP3): cuando el feed/URL no ofrece capítulos, Sonarpad ahora los carga desde el archivo descargado en segundo plano, de modo que la reproducción comienza de inmediato y los capítulos se aplican en cuanto están listos.
• Corregida la carga de capítulos para episodios de podcast descargados y abiertos como archivos multimedia locales normales: los capítulos incrustados ahora también están disponibles en ese caso, no solo al iniciar la reproducción desde la ventana Podcasts.
• Corregida la finalización de audiolibros MP3 con SAPI4 y SAPI5: el archivo final ahora se finaliza correctamente, evitando archivos incompletos o frágiles después de exportaciones largas.
• Añadida una barra de progreso explícita para la fase de finalización en todos los modos de creación de audiolibros: después de la creación, Sonarpad anuncia y muestra la finalización con progreso visible.
• Corregido un error en las voces de diálogo: los parámetros de velocidad/tono/volumen de la primera y segunda voz de diálogo ahora se aplican correctamente durante la síntesis.
• Mejorada la detección de codificación para archivos japoneses `.txt`: se añadió un fallback seguro Shift_JIS/CP932 en casos de mojibake, preservando el comportamiento existente para UTF/diacríticos/chino.
• Refactorización interna de seguridad: conversión a implementaciones seguras donde fue posible y reducción drástica de líneas de código unsafe.

Versión 0.6.7 – 2026-03-02
Mejoras
• Ora il programma riesce a gestire Sostituisci tutto in modo massivo su file grandi con un gran numero di sostituzioni.
• Traducción polaca actualizada gracias a DJ Graco.
• Añadida la traducción lituana.
• Añadida la traducción china.
• A partir de ahora, se publicarán compilaciones beta frecuentes en la sección Releases del proyecto, para que los usuarios puedan probar los nuevos cambios antes de la próxima versión estable.
• Añadido el atajo `Ctrl+.` para insertar el carácter de puntos suspensivos (…).
• Mejorado el soporte de capítulos en podcasts: la navegación por capítulos ahora es más fiable, también en episodios directos/streaming donde los capítulos no están incrustados en el archivo MP3, usando metadatos de capítulos desde feed/URL como fallback cuando están disponibles. Añadidos los atajos `Ctrl+Alt+PageUp` (capítulo anterior) y `Ctrl+Alt+PageDown` (capítulo siguiente).
• Reorganizadas las carpetas de salida en `Documentos\\Sonarpad`: los archivos ahora se guardan en subcarpetas dedicadas `audiobooks`, `documents`, `recordings` y `media`, con migración automática desde rutas heredadas.
• Mejorado el soporte para archivos de texto muy grandes (incluidos 60 MB): apertura y navegación línea por línea más fluidas, especialmente con lectores de pantalla.
• Guías actualizadas para todos los idiomas y recursos de localización actualizados en toda la app, incluidas donaciones y traducciones del instalador NSIS (nuevas cadenas de instalación en chino simplificado y lituano, además de completar la traducción ucraniana del setup).
• Añadido soporte global de proxy de red (HTTP/HTTPS y SOCKS5/SOCKS5H) para funciones en línea, con validación al guardar Opciones: los proxies no válidos se avisan y se eliminan automáticamente.
• Añadida una nueva función en Herramientas: "Reproducir audio en streaming...", que permite pegar una URL (YouTube o enlace multimedia directo), elegir el formato de salida y el perfil de calidad/bitrate (incluida calidad/bitrate original para MP3 y MP4) y reproducirla en el reproductor de Sonarpad.
• Añadido soporte para la tecla multimedia de sistema Reproducir/Pausar (auriculares/teclado): ahora controla tanto la reproducción multimedia como la pausa/reanudación de la lectura de texto (con prioridad para el reproductor multimedia cuando ambos están activos).
• Añadida en Archivo > Archivos recientes la nueva opción "Limpiar archivos recientes" para vaciar rápidamente la lista de documentos recientes.
• Ampliadas las opciones de bitrate en la conversión de audio y en la grabación de podcast: añadidos valores más bajos (64/96 kbps) y ampliado MP3 hasta 320 kbps, con validación y manejo del codificador alineados.
• Ampliadas las opciones de división de audiolibros por tiempo hasta 60 minutos.
• Mejorada la división de audiolibros por partes: ahora se puede introducir manualmente el número de partes, con validación de 1 a 100.
• Añadido el nuevo modo Ver > Solo lectura para bloquear ediciones accidentales del texto manteniendo la lectura y navegación completas de los documentos.
• Añadida una barra de progreso accesible durante las actualizaciones del programa, para que los lectores de pantalla puedan seguir en tiempo real el avance de la descarga.
• Añadida una nueva barra de estado discreta en la ventana principal con recuento de caracteres, palabras y posición línea/columna (por ejemplo: "Caracteres (con espacios): 11. | Palabras: 2. | Ln 1, Col 12"), sin interferir con el foco de NVDA.
• Añadida una nueva opción en el menú Ver para Ajuste de línea, que permite activar o desactivar rápidamente el ajuste sin abrir Opciones.
• Añadidas en Editar > Texto nuevas acciones para aumentar/reducir sangría, con atajos Ctrl+Shift+. (indentar) y Ctrl+Shift+, (desindentar), porque cuando “Mostrar voces en el editor” está activo la tecla Tab queda reservada para navegar el panel de voces.
• Añadida la visualización localizada de fecha y hora en artículos RSS y episodios de podcast, con formato adaptado al idioma de la interfaz.
• Añadida en el menú contextual RSS una nueva acción para compartir por correo electrónico el artículo seleccionado.
• Añadidas opciones granulares de confirmación de borrado en Opciones > RSS y podcast: para RSS (feed/artículo/ambos/ninguno) y para Podcasts (podcast/episodio/ambos/ninguno).
• Añadida copia rápida RSS configurable con Ctrl+C (Opciones > RSS y podcast): copiar titular, URL, contenido del artículo o todo junto.
• Unificado el flujo de RSS: “Añadir fuente” ahora acepta tanto URL de feed como palabras clave (generando automáticamente el feed de Google News), sin necesidad de una búsqueda separada.
• Al pulsar Ctrl+A ahora se anuncia la finalización de la acción para ofrecer una respuesta más clara en lectores de pantalla.
• Añadido Shift+F3 para "Buscar anterior" en el menú Editar, junto a F3 "Buscar siguiente".
• Mejorado el mensaje de reemplazo con singular/plural correcto (por ejemplo, “1 reemplazo realizado” frente a “2 reemplazos realizados”).
• Añadida en la ventana del diccionario la selección de idioma de búsqueda, con valor predeterminado Auto (idioma de la interfaz) y opción de ajuste manual.
• Añadida una nueva pestaña de Atajos en Opciones para personalizar combinaciones de teclas, con detección de conflictos y aviso cuando un atajo ya está asignado a otra acción.
• Añadido soporte inicial para parámetros de línea de comandos: `-h`/`--help` muestran la ayuda rápida y `--version` muestra la versión del programa.
• Mejorada la claridad del ajuste manual de velocidad y tono: los campos manuales ahora usan una escala centrada en 100, donde 100 corresponde al valor normal.
• Mejorada la selección de voces Microsoft tanto en Opciones > Voz como en el panel de voces del editor: se añadió un combobox de idioma localizado para filtrar voces por idioma, manteniendo el modo “solo voces multilingües” como una lista única sin división por idioma (con el combobox de idioma oculto cuando está activo).
• Añadida la configuración de voz para diálogos en Opciones > Voz con navegación completa por Tab, usando el mismo modelo de voces de la interfaz principal (motor, filtro de idioma Edge, voz y velocidad/tono/volumen con etiquetas); añadida también una segunda voz de diálogos opcional con los mismos controles (motor, filtro de idioma Edge, voz, velocidad/tono/volumen) para alternar diálogos; las reglas de diálogos se guardan en configuración `.ini`, sin modificar el texto del documento.
• Mejorada la etiqueta de Deshacer: la opción Editar > Deshacer ahora muestra qué acción se va a deshacer (por ejemplo, edición de texto, comentar/descomentar líneas o inserción de etiqueta de voz), manteniéndose no disponible cuando no hay nada que deshacer.
Correcciones de errores
• Corregido el soporte de apertura RTF: los archivos `.rtf` ahora se extraen y se muestran como texto legible, no como marcado RTF en bruto (p. ej. `{\\rtf1...}`).
• Corregida la apertura de archivos de texto chinos codificados en GB18030/GBK: Sonarpad ahora los detecta y decodifica correctamente, evitando texto ilegible (mojibake).
• Mejorada la creación de audiolibros M4B con metadatos y marcadores de capítulo; corregido el problema "chipmunk" (voz demasiado aguda/rápida) en los archivos M4B generados.
• Corregida la interfaz de bitrate en la ventana de guardado de audiolibros: se eliminaron textos hardcoded en italiano y se añadió 64 kbps entre los bitrates seleccionables.
• Corregido "Guardar todo" (Ctrl+Shift+S): ahora se detectan de forma fiable todos los documentos abiertos modificados (incluidas pestañas nuevas/sin guardar) y Guardar todo guarda cada uno correctamente, abriendo "Guardar como" cuando hace falta.
• Corregido el orden de artículos RSS de Google News: cuando hay fecha disponible, los artículos ahora se muestran del más reciente al más antiguo.
• Corregida la asociación de etiquetas en NVDA en la ventana del diccionario: el campo de búsqueda y el combo de idioma ahora anuncian la etiqueta correcta.
• Corregida la navegación de teclado en la ventana Propiedades de RSS/Podcast: Tab/Shift+Tab ahora llegan al botón Aceptar, Enter activa Aceptar, Esc cierra de forma segura y el foco vuelve correctamente a la lista RSS/Podcast.
• Corregido el historial de deshacer en RSS/Podcast: Ctrl+Z ahora admite deshacer multinivel para eliminaciones (artículos/episodios y fuentes), no solo la última acción.
• Mejorados los avisos de eliminación en RSS/Podcast con mensajes explícitos (RSS eliminado, artículo RSS eliminado, episodio de podcast eliminado).
• Mejorado el foco tras eliminar/deshacer en RSS/Podcast: en RSS se selecciona de forma fiable el primer feed cuando hace falta y se reducen repeticiones de anuncios del lector de pantalla durante la reselección diferida.

Versión 0.6.6 – 2026-02-13
Mejoras
• Añadida "Formateo automático para TTS" en el menú Editar para preparar rápidamente el texto para voz (elimina markdown/comillas y recompone líneas partidas).
• Mejorada la inserción de etiquetas de voz: cuando hay texto seleccionado, ahora las etiquetas se aplican correctamente tanto a una sola línea como a selecciones multilínea.
• Añadida una opción en Configuración de audio para elegir la carpeta predeterminada de guardado de audiolibros (predeterminada: Documentos\\Sonarpad Audiobooks).
• En el cuadro de guardado de audiolibro, cuando está activa la división en partes, se añadió una nueva opción (activada por defecto) para crear una subcarpeta dedicada a las partes generadas.
• La exportación de audiolibros ahora guarda MP3 en estéreo con bitrate elegido por el usuario para voces Edge, SAPI5 y SAPI4.
• Añadido soporte para voces SAPI5 de 32 bits mediante bridge, para usar también voces disponibles solo en motores de 32 bits.
• Reorganizadas las funciones de voz en un menú dedicado "Voz y audio" y añadida/aclarada la opción "Convertir audio", útil para convertir cualquier archivo multimedia compatible a MP3, AAC, OGG, Opus, FLAC, WAV y AIFF.
• Añadida la eliminación de artículos RSS individuales y episodios de podcast individuales (tecla Supr + menú contextual con confirmación), sin eliminar toda la fuente RSS/podcast, con deshacer de la última eliminación (artículo/episodio individual o fuente RSS/podcast completa).
• Añadida la exportación de feeds RSS a OPML en la ventana RSS, para guardar y reimportar fácilmente las fuentes actuales.
• Añadida la función "Buscar RSS por palabra clave" en la ventana RSS: al introducir una palabra clave se genera automáticamente la URL RSS de Google News y se abre el diálogo de añadir fuente ya prellenado, para crear feeds temáticos en un solo paso.
• Añadida la traducción serbia gracias a Mila Kuran.
• Añadida la traducción ucraniana gracias a Ivan Shtefuriak.
• Añadida la apertura múltiple de archivos multimedia: al abrir varios archivos juntos se crea una cola de reproducción en lugar de sustituir el archivo actual.
• Añadidos atajos de salto variable durante la reproducción: con base de 1 minuto, Izquierda/Derecha salta 60s, Shift+Izquierda/Derecha salta 20s y Ctrl+Izquierda/Derecha salta 3 minutos.
• Añadidos atajos para pista anterior/siguiente en el reproductor: Ctrl+PageUp y Ctrl+PageDown.
• Añadida la opción "Restablecer volumen" y agrupadas las acciones de reinicio en un submenú dedicado "Restablecer" en Reproducción, junto con "Restablecer velocidad" y "Restablecer tono".
• Mejoras del instalador: setup.exe ahora permite elegir entre asociar todos los tipos de archivo compatibles o seleccionar manualmente las extensiones; el MSI también ofrece selección por extensión en el árbol de características (el valor predeterminado se mantiene: todas activadas).
• Añadido el nuevo menú "Ventana" con la opción "Documentos abiertos..." para cambiar rápidamente a cualquiera de los archivos abiertos.
• Actualizada la opción Ver > Fuente: se reemplazó el selector completo por un submenú rápido con fuentes comunes (Arial, Calibri, Consolas, Segoe UI, Tahoma, Verdana, Times New Roman, Georgia), manteniendo el tamaño de texto actual.
• Mejorada la lectura de RSS y podcasts con dos avisos diferenciados: los nodos de fuente anuncian "nuevos elementos" cuando un feed/podcast tiene novedades, mientras que los artículos RSS y episodios de podcast individuales anuncian "no leído"/"no reproducido"; este comportamiento se puede desactivar desde Opciones.
Correcciones de errores
• Corregida la extracción de texto EPUB para libros con comentarios HTML inline (<!-- ... -->): ahora el texto de los capítulos se analiza correctamente en lugar de omitirse parcial o totalmente.
• Corregido el diccionario Wiktionary en español y la caché del diccionario: palabras como "agua" ahora se encuentran correctamente y las entradas antiguas de "Palabra no encontrada" ya no se reutilizan.
• Corregida la codificación al importar artículos RSS en algunas fuentes españolas (p. ej., El Mundo): los acentos y la "ñ" ahora se muestran correctamente en el editor temporal.
• Corregida la decodificación ANSI de archivos centroeuropeos (p. ej., checo/polaco): Sonarpad ahora distingue mejor entre UTF-8 y ANSI y elige la página de códigos correcta (incluida Windows-1250), evitando diacríticos corruptos.
• Corregida la persistencia de fuentes RSS con parámetros en la URL (p. ej., `rss.aspx?c=...`): estos feeds ahora se guardan y restauran correctamente tras reiniciar Sonarpad.
• Corregida la apertura de archivos puntero de Google Drive (`.gdoc`, `.gsheet`, `.gslides`) desde el menú contextual del Explorador: si la lectura directa falla con “Incorrect function (os error 1)”, Sonarpad ahora usa un fallback por shell-open y el documento se abre correctamente.
• Corregida la lectura de archivos Excel legacy `.xls` (Excel 2010): los archivos binarios antiguos ahora se detectan y decodifican correctamente en lugar de mostrar texto corrupto (p. ej. `ÐÏ_à¡±...`).
• Corregido el flujo de anuncios del corrector ortográfico: los errores vuelven a anunciarse al revisar el texto más tarde, y el mismo error se informa de nuevo si se borra y se vuelve a escribir.
• Corregidas las operaciones de texto por líneas (p. ej. Ctrl+Q / Ctrl+Shift+Q, ordenar/invertir/únicas/unir líneas): al seleccionar una sola línea con Mayús+Flecha abajo ya no se unen ni se truncan las líneas adyacentes.
• Corregido el comportamiento multinea en operaciones de texto por líneas (Ctrl+Q / Ctrl+Shift+Q y herramientas relacionadas): cuando RichEdit entrega separadores de línea solo CR, ahora se normalizan correctamente y se procesan todas las líneas seleccionadas sin cortar el primer carácter.
• Ampliada la normalización de entrada TTS para símbolos visibles de espacio/tab/nueva línea (␠/U+2420, ␣/U+2423, ␉/U+2409, ␊/U+240A, ␍/U+240D, ␤/U+2424), que con voces multilingües podían causar repetición de párrafos.
• Refinada la sanitización del texto para Edge TTS con una única tubería de validación: normalización de espacios extraños/invisibles, compactación de secuencias largas de puntuación (como "...", "!!!", "???") y omisión de fragmentos formados solo por puntuación para evitar bucles de reproducción.
• Corregido el anuncio del tiempo de reproducción (Ctrl+I) para streams MP3/podcast: el tiempo actual ahora se limita a la duración de la pista y la reproducción se detiene automáticamente si la posición supera el final.
• Mejorada la cobertura de localización del instalador: setup.exe ahora incluye también checo, polaco, francés y serbio, mientras que el MSI se mantiene como un único paquete en-US para evitar confusión en las releases.
• Corregida la limpieza en desinstalación de entradas del menú contextual: "Abrir con Sonarpad" ahora se elimina de forma fiable, también en escenarios de registro heredados.
• Corregida la fiabilidad de pausa/reanudar en SAPI5: la pausa con F4 ahora funciona correctamente y al reanudar vuelve al punto esperado en lugar de reiniciar desde el principio.
• Corregido el flujo pausa + salto + reanudar en la reproducción multimedia: tras pausar y mover con Izquierda/Derecha, al pulsar Espacio ahora reanuda de forma fiable desde la posición actual en lugar de detenerse o reiniciar desde el inicio.

3. Añadido el servicio opcional Sonarpad AI para las audiodescripciones con IA. Los usuarios pueden seguir usando su propia clave API de Gemini o elegir el servicio Sonarpad e introducir un código Sonarpad personal. El código se protege con Windows DPAPI. En el modo de servicio, los fragmentos de vídeo preparados se cargan directamente desde el PC del usuario a Google mediante una URL temporal de carga de Google; sonarpad.com no recibe ni almacena los bytes del vídeo. El backend solo autoriza el acceso, impone el modelo Gemini/Standard y los límites de uso, contabiliza el consumo y devuelve la respuesta de Gemini.

Version 0.6.5 – 2026-02-07
Mejoras
• Traducción al español mejorada gracias a Arturo Fernandez Rivas.
• Se agregó una opción para dividir audiolibros EPUB por capítulos.
• Las importaciones RSS ahora usan una pestaña temporal dedicada (título localizado); Guardar como la convierte en un documento normal.
• Los mensajes del lector de pantalla ahora también se envían a JAWS cuando está disponible.
Correcciones de errores
• La lectura desde el cursor (F5) ahora empieza exactamente en el cursor. Antes podía comenzar un par de líneas arriba porque el desplazamiento del cursor no coincidía con las posiciones CRLF/UTF-16.
• Corregido un problema de redibujado: al escribir sobre una selección, el texto anterior podía desaparecer hasta mover la selección.
• Corregido el parseo de capítulos EPUB: las páginas de portada o solo con imágenes ya no generan lectura de CSS (p. ej., "padding") ni títulos "Sconosciuto".
• Corregido el fallo al dividir por tiempo audiolibros desde EPUB: Edge TTS podía fallar con chunks vacíos o demasiado largos ("Edge audio not sent").
• Se decodifican las entidades HTML en los artículos RSS (por ejemplo &quot;, &amp;, &lt;, &gt;).
• Guardar/Guardar como ahora propone el nombre del archivo existente al guardar formatos no sobrescribibles (p. ej., EPUB), en lugar de la primera línea.
• Se corrigió un problema por el que los podcasts con nuevos episodios no se anunciaban como no reproducidos, y se renombró "No escuchado" a "No reproducido" por ser más profesional.

Version 0.6.4 – 2026-02-05
Mejoras
• El programa se ha renombrado a Sonarpad para dar mayor enfasis al sonido y al audio, que son la clave de este programa.
• Añadida la selección de pistas de audio en el menú Reproducción para archivos multimedia con múltiples pistas de audio (ej. MKV con varios idiomas).
• Los podcasts ahora indican claramente los no escuchados con el prefijo "No escuchado" antes del nombre.
• Nuevo sistema de etiquetas para cambiar la voz en el texto. Ejemplos:
  - Voces Microsoft (Edge): <voice edge it-IT-IsabellaNeural>Hola</voice>
  - Voces SAPI5: <voice sapi5 Microsoft Helena Desktop>Hola</voice>
  - Voces SAPI4: <voice sapi4 #1>Hola</voice>
  - Con velocidad/tono/volumen: <voice edge it-IT-ElsaNeural speed=-20 pitch=-5 volume=-10>Hola</voice>
• Enriquecidas las categorias de podcasts.
• Añadida una opción en el menú contextual para crear un audiolibro desde la selección.
• Añadida la división de audiolibros por duración, con la posibilidad de elegir el nombre del primer archivo.
• Localizada la etiqueta del autor en la lectura de artículos (ej. "por", "by", "di").
• Añadidas opciones de indentación (tabulaciones/espacios con anchura) y Tab/Mayús+Tab para indentar/desindentar líneas seleccionadas.
• Corregida la limpieza de Markdown: ahora gestiona los bullets '*' cuando no se conservan las listas.
Correcciones de errores
• Corregido un error por el cual los audiolibros con SAPI4 podian crearse de forma diferente a lo esperado.
• Ventana Buscar en archivos: al pulsar Intro en un resultado ahora abre en la posición correcta del fragmento y Esc vuelve a los resultados.
• Ventana Opciones: se ajustó el diseño visual de las pestañas General, Voz, Editor y Audio para evitar controles faltantes o recortados.
• Corregido un problema de marcadores al cambiar la velocidad de reproducción.
• Corregido un problema con Podcast Index y las categorías que no se mostraban correctamente.
• Corregido el problema del apóstrofo que cortaba la lectura: ya no hay lectura separada para diálogos, se usan las etiquetas de voz.

Versión 0.6.3 – 2026-01-30
Mejoras
• Mejorada la detección del micrófono.
• Añadida reproducción instantánea para todos los formatos.
Correcciones
• Corregido el fallo en la ventana de categorías de podcasts.

Versión 0.6.2 – 2026-01-30
Nuevas funcionalidades
• Añadida la ejecución de archivos (Shift+F5). Los usuarios pueden seleccionar un intérprete (ej. python) en Opciones, buscarlo en el ordenador, y presionando Shift+F5 se ejecuta el script actual. Los archivos HTML se abren en el navegador.
• Añadido soporte para archivos de puntero de Google Docs (.gdoc, .gsheet, .gslides), que se abren automáticamente en el navegador predeterminado.
• Añadido soporte para el formato de audiolibro M4B (Apple/AAC).
• Añadida la opción "Mostrar episodios" en el menú contextual de resultados de búsqueda de podcasts para explorar y reproducir episodios sin suscribirse.
• Añadida la función "Ir a línea" (menú Editar o Ctrl+J) para saltar rápidamente a un número de línea específico.
• Añadidas opciones en el menú contextual para ordenar feeds RSS y podcasts (alfabéticamente o por fecha).
• Añadidos feeds RSS predeterminados en vietnamita.
• Añadida una casilla de prueba de micrófono en el diálogo de grabación para verificar los niveles antes de comenzar.
• Añadida "Mostrar descripción" para episodios de podcast en el menú contextual.
• Añadido soporte para formatos de audio/video extendidos vía FFmpeg: mkv, avi, mov, m4v, webm, mpg, ts, wmv, flv, vob, 3gp, flac, ogg, wma, aiff.
• Añadida lectura sincronizada de subtítulos (srt, vtt, ass, sub, sbv, lrc, smi) con NVDA o voz seleccionada. El programa busca un archivo de subtítulos con el mismo nombre que el archivo multimedia. Añadidas las opciones "Importar subtítulos" y "Eliminar subtítulos" en el menú Reproducción para archivos con nombres diferentes.
• Añadidas asociaciones de archivos para todos los nuevos formatos de audio/video soportados en el menú contextual "Abrir con Sonarpad".
• Añadida configuración para ajustar el pitch de cualquier archivo.
• Añadida opción en Configuración General para activar o desactivar los informes de errores anónimos. Añadida una entrada en el menú Ayuda para crear un archivo ZIP de diagnóstico.
• Añadida opción para usar una voz diferente para los diálogos, tanto para la lectura en vivo como para la creación de audiolibros.
• Añadido el explorador de categorías de podcasts para explorar podcasts por categoría (negocios, arte, deportes, etc.).
Mejoras
• Abrir un archivo de audio/video desde el Explorador ahora abre directamente la vista del reproductor en lugar del editor de texto.
• Eliminada la solicitud de OCR para PDFs no accesibles; el OCR ahora se realiza automáticamente para mejorar la velocidad y experiencia del usuario.
• Mejorada la Terminal Accesible: la lectura NVDA ahora recuerda la última línea leída para mejor continuidad.
• SAPI 4: La creación de audiolibros ahora está completamente paralelizada y es casi instantánea. Añadida una solicitud para elegir el número de procesos concurrentes.
• SAPI 4: Eliminado el cuello de botella WAV-MP3 convirtiendo fragmentos en paralelo durante la síntesis.
• SAPI 4: Mejorado el manejo de errores y limpieza automática de archivos temporales.
• Diálogo Buscar: Renombrado "Regex" a "Expresión regular" para mayor claridad y añadidas las traducciones faltantes para las opciones de búsqueda.
• Audiolibros M4B: Mejor manejo de salida; dividir por partes/marcadores ahora produce un único archivo M4B con metadatos de capítulos incluyendo título y autor.
• Reproductor: Corregida la precisión de marcadores y anuncios de tiempo cuando la velocidad de reproducción no es 1.0x.
• Restaurada la navegación Ctrl+Tab y Ctrl+Shift+Tab en Opciones.
• Añadida una opción en el menú Reproducción para restablecer instantáneamente la velocidad Normal (1.0x).
• Actualizadas todas las dependencias a las últimas versiones para mejor rendimiento y estabilidad.
• Integrado FFmpeg con carga dinámica de DLL para garantizar compatibilidad sin bloquear el inicio.
• Actualizados los filtros de descarga de podcasts para incluir los nuevos formatos de audio/video.
• Impedido que Ctrl+S guarde archivos de audio/video para evitar corrupción.
• Mejorada la importación de transcripciones de YouTube haciéndola más robusta y resiliente.
• Mejorada la robustez de la división en partes de audiolibros, asegurando que no se pierda texto.
• El instalador ahora es completamente multilingüe, soportando Italiano, Inglés, Español, Portugués, Sueco y Vietnamita según el idioma del sistema del usuario. El inglés es el predeterminado para sistemas no soportados.
• Categorías de podcasts: presionar Enter en una categoría ahora confirma la selección (equivalente al botón OK).
• Mejorado el sistema de detección de bloqueos para evitar falsos positivos cuando hay diálogos modales abiertos (mensajes de error, "texto no encontrado").
Correcciones
• Corregido un error donde el changelog no se abría al inicio.
• Corregido un error donde la solicitud de OCR no aparecía para PDFs no accesibles abiertos desde el Explorador.
• Corregido un error de inicio que podía causar pérdida de foco o cierre de ventanas inmediatamente después de abrir.
• Corregido un error crítico en la búsqueda regex que impedía encontrar texto, incluyendo problemas con "Búsqueda circular" y la opción "El punto equivale a nueva línea" con terminaciones de línea de Windows.
Localización
• Añadida la traducción al polaco.
• Añadida la traducción al francés.
• Añadida la traducción al checo (gracias a Radek Žalud y Jiri Holzinger).

Versión 0.6.1 – 2026-01-20
Correcciones
• Corregido un error por el cual, al activar “Mostrar voces en el editor” y reproducir un podcast, la reproducción se detenía.
• Corregido un problema por el cual algunos podcasts no podían añadirse mediante URL porque la dirección se truncaba.
• Corregido un error por el cual ya no era posible añadir URLs normales en la función de feeds RSS.
• Corregido un problema por el cual el idioma de Wikipedia se mostraba en varias pestañas de configuración.
• Eliminada la creación de algunos archivos de depuración que se generaban incluso en modo release.
Mejoras
• Mejorado el soporte para las voces de Microsoft, que ahora se reproducen mediante un método dedicado con un user agent diferente.
• Añadido soporte para archivos MP4.

Versión 0.6.0 – 2026-01-20
Nuevas funciones
• Añadido el corrector ortográfico. Desde el menú contextual es posible comprobar si la palabra actual es correcta y, en caso contrario, obtener sugerencias.
• Añadida la importación y exportación de podcasts mediante archivos OPML.
• Añadido soporte para la búsqueda en Podcast Index además de iTunes. El usuario puede introducir su API key y API secret gratuitos (generados usando solo su correo electrónico).
• Añadido soporte para voces SAPI4, tanto para la lectura en tiempo real como para la creación de audiolibros.
• Añadido un fallback automático de OCR para PDFs no accesibles: cuando no se encuentra texto extraíble, el documento se reconoce mediante OCR.
• Añadido soporte de diccionario mediante Wiktionary. Al pulsar la tecla Aplicaciones se muestran las definiciones y, cuando están disponibles, también sinónimos y traducciones a otros idiomas.
• Añadida la importación de artículos desde Wikipedia con búsqueda, selección de resultados e importación directa en el editor.
• Añadido el atajo Shift+Enter en el módulo RSS para abrir un artículo directamente en el sitio web original.
Mejoras
• La selección del micrófono ahora siempre es respetada por la aplicación.
• En la ventana de podcasts, al pulsar Enter sobre un episodio, NVDA anuncia inmediatamente “cargando”, proporcionando confirmación inmediata de la acción.
• En los resultados de búsqueda de podcasts, al pulsar Enter ahora se realiza la suscripción al podcast seleccionado.
• Corregidas y mejoradas las etiquetas de los atajos Ctrl+Shift+O y Podcast Ctrl+Shift+P.
• La velocidad de reproducción y el volumen ahora se guardan en la configuración y se mantienen para todos los archivos de audio.
• Añadida una carpeta de caché dedicada para los episodios de podcasts. El usuario puede conservar los episodios mediante “Conservar podcast” en el menú Reproducir. La caché se limpia automáticamente cuando supera el tamaño configurado por el usuario (Opciones → Audio).
• Mejorada de forma significativa la obtención de artículos RSS utilizando libcurl con impersonación de Chrome e iPhone, garantizando compatibilidad con aproximadamente el 99 % de los sitios.
• Añadido el estado leído / no leído para los artículos RSS, con indicación clara en la lista RSS.
• La función Reemplazar todo ahora muestra también el número de reemplazos realizados.
• Añadido el botón Eliminar podcast al navegar por la biblioteca de podcasts mediante Tab.
Correcciones
• Eliminada la entrada redundante “pending update” del menú Ayuda (las actualizaciones ya se gestionan automáticamente).
• Corregido un error por el cual, al abrir un archivo MP3 y pulsar Ctrl+S, el archivo se guardaba y quedaba corrupto.
• Corregido un problema de interfaz donde “Batch Audiobooks” se mostraba como “(B)… Ctrl+Shift+B” (se eliminó la etiqueta redundante).
• Corregido el funcionamiento de las comillas inteligentes: cuando están habilitadas, las comillas normales ahora se sustituyen correctamente por comillas tipográficas.
• Corregido un error por el cual, al usar “Ir al marcador”, la velocidad de reproducción se restablecía a 1.0.
• Corregido un problema por el cual los episodios de podcasts ya descargados se volvían a descargar en lugar de usar la versión en caché.
Atajos de teclado
• F1 ahora abre la guía.
• F2 ahora comprueba si hay actualizaciones.
• F7 / F8 ahora permiten desplazarse al error ortográfico anterior o siguiente.
• F9 / F10 ahora permiten cambiar rápidamente entre las voces guardadas en favoritos.
Mejoras para desarrolladores
• Los errores ya no se ignoran silenciosamente: se han eliminado todos los patrones let _ = y los errores ahora se gestionan explícitamente (propagados, registrados o tratados con mecanismos de respaldo adecuados).
• El proyecto ahora no compila si hay advertencias: tanto cargo check como cargo clippy deben completarse sin avisos, con lints más estrictos y eliminación de allow donde sea posible.
• Eliminadas las implementaciones personalizadas de tipo strlen / wcslen. Las longitudes de cadenas y buffers UTF-16 ahora se derivan de datos gestionados por Rust, sin escanear memoria manualmente.
• La gestión de DLL se ha limpiado y centralizado en torno a libloading, evitando lógica de carga personalizada y análisis PE.
• Eliminados los helpers manuales para el parsing de bytes: ahora todo el parsing utiliza from_le_bytes / from_be_bytes sobre slices verificadas.
Estos cambios reducen el uso innecesario de unsafe, eliminan posibles comportamientos indefinidos y hacen que el código sea más idiomático, robusto y mantenible.

Version 0.5.9 - 2026-01-13
Nuevas funciones
• Aniadida la posibilidad de reordenar RSS desde el menu contextual (arriba/abajo/a posicion) con controles para posiciones no validas.
• Aniadido un menu contextual para los articulos con abrir sitio original y compartir por WhatsApp, Facebook y X.
• Aniadido el atajo Esc para volver desde articulos importados a la lista RSS.
• Aniadido el modo podcast: buscar, suscribirse y escuchar; reordenar suscripciones; Esc detiene la reproduccion y vuelve a la lista; Enter en un episodio inicia la reproduccion.
• Aniadido el control de velocidad de reproduccion para podcasts y archivos MP3.
• Aniadido Ctrl+T para ir a un tiempo especifico.
• Aniadido un boton de vista previa de voz despues del combo de volumen.
• Aniadida la funcion de regex para Buscar y Reemplazar, estilo Notepad++.
• Aniadida la importacion de RSS desde archivos OPML y TXT.
• Aniadida la casilla en Opciones para habilitar "Abrir con Sonarpad" en el Explorador de archivos, tambien en version portable.
Mejoras
• Mejorada la seleccion de velocidad, tono y volumen de las voces, respetando los limites maximos del TTS.
• Varias mejoras de RSS para descargar todos los articulos sin mover el foco de NVDA durante las actualizaciones.
• Mejorada la reproduccion de audio con un menu dedicado, anuncio del tiempo con Ctrl+I y volumen hasta el 300%.
• Aniadidos atajos faltantes para algunas funciones.
• Reorganizado el menu Editar con un submenu para las funciones de limpieza de texto.
• Reorganizadas las Opciones en pestanas, con Ctrl+Tab y Ctrl+Shift+Tab para moverse entre ellas.
• Resueltos los problemas de lectura de articulos: el lector RSS ahora muestra los articulos completos como en el navegador.
Correcciones
• Corregido un problema por el que la limpieza de Markdown eliminaba numeros al inicio de linea.
• Corregido AltGr+Z que activaba Undo.
• Corregido un problema por el que al grabar un audiolibro no se podia detener rapidamente.
Localizacion
• Aniadida la traduccion vietnamita (gracias a Anh Duc Nguyen).

Version 0.5.8 - 2026-01-10
Nuevas funciones
• Aniadido control de volumen para microfono y audio del sistema al grabar podcasts.
• Aniadida una nueva funcion para importar articulos desde sitios web o feeds RSS, incluyendo los feeds mas importantes para cada idioma.
• Aniadida una funcion para eliminar todos los marcadores del archivo actual.
• Aniadida la funcion para eliminar lineas duplicadas y lineas duplicadas consecutivas.
• Aniadida la funcion para cerrar todas las pestanas o ventanas excepto la actual.
• Aniadida la entrada Donaciones en el menu Ayuda para todos los idiomas.
Mejoras
• Mejorado el terminal accesible para evitar algunos bloqueos.
• Mejoradas y corregidas las access key y los atajos de teclado del programa.
• Corregido un problema por el que al cerrar la ventana de reproduccion de audio la reproduccion no se detenia.
• Aniadidas ventanas de confirmacion para acciones importantes (p. ej., eliminar lineas duplicadas, eliminar guiones al final de linea, eliminar todos los marcadores del archivo actual). No se muestra confirmacion si la accion no se aplica.
• Aniadida la posibilidad de eliminar feeds/sitios RSS de la biblioteca seleccionandolos y pulsando Supr.
• Aniadido un menu contextual en la ventana RSS para modificar o eliminar feeds/sitios RSS.
• Eliminada la casilla para mover la configuracion a la carpeta actual; ahora el programa lo gestiona automaticamente (si la carpeta del exe se llama "sonarpad portable" o el exe esta en una unidad extraible, guarda en la carpeta del exe en `config`, si no en `%APPDATA%\\Sonarpad`, con fallback a `config` si la carpeta preferida no es escribible).

Version 0.5.7 - 2026-01-05
Nuevas funciones
• Aniadida opcion para grabar audiolibros en lote (conversion multiple de archivos y carpetas).
• Aniadido soporte para archivos Markdown (.md).
• Aniadida eleccion de codificacion al abrir archivos de texto.
• Aniadida opcion en el terminal para anunciar nuevas lineas con NVDA.
Mejoras
• La grabacion de audiolibros se guarda ahora en MP3 nativo cuando se selecciona.
• El usuario puede elegir donde colocar el asterisco * que indica cambios no guardados.
• Mejorado el sistema de actualizacion para ser mas robusto en diferentes escenarios.
• Aniadida en el menu Editar la funcion para eliminar guiones al final de linea (util para textos OCR).

Version 0.5.6 - 2026-01-04
Correcciones
  Mejorado Buscar en archivos: al pulsar Enter abre el archivo exactamente en el fragmento seleccionado.
Mejoras
  Soporte PPT/PPTX.
  Para formatos no textuales, Guardar ahora propone siempre .txt para no romper el formato (PDF/DOC/DOCX/EPUB/HTML/PPT/PPTX).
  Grabacion de podcast desde microfono y/o audio del sistema (menu Archivo, Ctrl+Shift+R).

Version 0.5.5 - 2026-01-03
Nuevas funciones
• Aniadido un terminal accesible optimizado para mucho output y lectores de pantalla (Ctrl+Shift+P).
• Aniadida la opcion de guardar la configuracion en la carpeta actual (modo portable).
Correcciones
• Mejorados los fragmentos de Buscar en archivos para que la vista previa quede alineada con la coincidencia.

Version 0.5.4 – 2026-01-03
Mejoras
• Correccion de Normalizar espacios en blanco (Ctrl+Shift+Enter).
• Soporte HTML/HTM (abrir como texto).

Version 0.5.3 – 2026-01-02
Nuevas funciones
• Se agrego Buscar en archivos.
• Se agregaron nuevas herramientas de texto: Normalizar espacios en blanco, Salto de linea duro y Quitar Markdown.
• Se agrego Estadisticas de texto (Alt+Y).
• Se agregaron nuevos comandos de lista en el menu Editar:
• Ordenar lineas (Alt+Shift+O)
• Eliminar duplicados (Alt+Shift+K)
• Invertir lineas (Alt+Shift+Z)
• Se agregaron Comentar / Descomentar lineas (Ctrl+Q / Ctrl+Shift+Q).
Localizacion
• Se agrego la localizacion en espanol.
• Se agrego la localizacion en portugues.
Mejoras
• Cuando un archivo EPUB esta abierto, Guardar cambia automaticamente a Guardar como y exporta el contenido como .txt para evitar la corrupcion del EPUB.

## 0.5.2 - 2026-01-01
- Se agrego un changelog.
- Se agregaron opciones "Abrir con Sonarpad" y asociaciones de archivos compatibles durante la instalacion.
- Se mejoro la localizacion de mensajes (errores, dialogos, exportacion de audiolibro).
- Se agrego la seleccion de partes al usar "Dividir audiolibro por texto", con la opcion "Requerir el marcador al inicio de la linea".
- Se agrego la importacion de transcripciones de YouTube con seleccion de idioma, opcion de marca de tiempo y mejoras de foco.

## 0.5.1 - 2025-12-31
- Actualizaciones automaticas con confirmacion, manejo de errores y notificaciones mejoradas.
- Mejoras en exportacion de audiolibros (division por texto, SAPI5/Media Foundation, controles avanzados).
- Mejoras en TTS (pausa/reanudar, diccionario de reemplazos, favoritos).
- Menu Ver y paneles de voces/favoritos, color y tamano del texto.
- Idioma predeterminado del sistema y mejoras de localizacion.
- CI y empaquetado Windows (artefactos, MSI/NSIS, cache).

## 0.5.0 - 2025-12-27
- Refactor modular (editor, manejo de archivos, menu, busqueda).
- Workflow de compilacion/empaquetado Windows y actualizaciones de README/licencia.
- Arreglo de navegacion TAB en la ventana de Ayuda.

## 0.5 - 2025-12-27
- Actualizacion preliminar del numero de version.

## 0.1.0 - 2025-12-25
- Version inicial: estructura del proyecto y README.
