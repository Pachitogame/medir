# medir

Herramienta de línea de comandos desarrollada en Rust para medir cuánto tarda en ejecutarse un programa en Linux y observar cómo varían su uso de CPU y su memoria residente durante la ejecución.

## Funcionalidades

- Ejecuta un programa con sus argumentos y conserva su salida estándar.
- Muestra el tiempo transcurrido, el porcentaje de CPU y la memoria residente (RSS) en cada muestra.
- Resume la duración de la ejecución y la RSS máxima observada.
- Distingue entre una salida con código y una terminación por señal.
- Identifica el ejecutable en el mensaje de error si falla el arranque.

## Alcance y limitaciones

`medir` observa el proceso que lanza y sus hilos. Los procesos descendientes quedan fuera de la medición. Por ejemplo, si ejecutas un intérprete de comandos que lanza otros programas, las muestras corresponden al intérprete.

La pausa entre muestras es de 100 ms. La RSS máxima del resumen es el mayor valor observado durante esas lecturas. Un pico breve de memoria puede pasar entre dos muestras.

El porcentaje de CPU se calcula a partir de dos lecturas consecutivas. Por eso la primera muestra indica `CPU=—`. En cambio, `CPU=0.0 %` indica que se pudo calcular el porcentaje y que el valor se muestra como cero. Un 100 % equivale aproximadamente al uso completo de un núcleo lógico.

El tiempo real se mide desde el inicio del lanzamiento hasta que `medir` detecta la terminación. En programas muy breves, como `true`, puede obtenerse una sola muestra y aparecer `CPU: sin intervalo medible`.

## Requisitos

- Linux con `/proc` disponible. El proyecto se ha probado en Ubuntu bajo WSL.
- El comando `getconf` disponible en el entorno de ejecución. `medir` utiliza `getconf CLK_TCK` para convertir los ticks de CPU en segundos.
- Rust y Cargo para compilar desde el código fuente.

## Compilación

```bash
git clone https://github.com/Pachitogame/medir.git
cd medir
cargo build --release
```

El ejecutable se genera en `target/release/medir`.

## Ejemplos de uso

### Medir un programa

```bash
./target/release/medir -- sleep 1
```

Escribe el nombre del programa después de `--` y, a continuación, sus argumentos. Este ejemplo permite observar un proceso que pasa aproximadamente un segundo esperando.

### Observar un proceso que utiliza CPU

```bash
./target/release/medir -- bash -c 'for ((i=0; i<500000; i++)); do :; done'
```

El bucle se ejecuta dentro del propio proceso de Bash. Puedes comparar sus muestras de CPU con las de `sleep 1`.

### Guardar el informe en un archivo

```bash
./target/release/medir -- printf '<%s>\n' "hola mundo" fin 2> informe.txt
```

En la terminal verás dos líneas, `<hola mundo>` y `<fin>`. Las mediciones se escriben en `informe.txt`. Si el programa medido también escribe en la salida de error estándar, esos mensajes aparecerán en el mismo archivo.

### Consultar cómo terminó el programa

```bash
./target/release/medir -- sh -c 'exit 15'
```

La última línea del informe será `Código de salida: 15`. Si el proceso termina por una señal, el informe indica su número. El código que muestra el informe pertenece al programa medido. Cuando la medición se completa correctamente, `medir` devuelve `0`, incluso si el programa devuelve otro código.

## Uso en Windows con WSL

Desde PowerShell, abre Ubuntu:

```powershell
wsl -d Ubuntu
```

En la terminal de Ubuntu, entra en la carpeta donde clonaste `medir` y ejecuta los comandos de compilación y uso indicados arriba. Para los proyectos guardados en la unidad `C:` de Windows, la ruta en Ubuntu comienza por `/mnt/c/`.

## Pruebas

```bash
cargo test --release
```

Las pruebas unitarias comprueban la interpretación de los ticks de CPU y de la RSS leídos desde `/proc`. Las pruebas de terminal verifican el paso de argumentos, la conservación de la salida estándar, el fallo al iniciar un ejecutable y el informe de terminación por código o por señal.

## Estructura del proyecto

| Archivo | Responsabilidad |
| --- | --- |
| `src/main.rs` | Interpreta los argumentos de la línea de comandos e inicia la medición. |
| `src/ejecucion.rs` | Lanza el proceso, coordina el muestreo y detecta cuándo termina. |
| `src/procfs.rs` | Lee los archivos de `/proc` e interpreta los datos de CPU y memoria. |
| `src/informe.rs` | Presenta las muestras, el resumen y el estado de terminación. |
| `tests/terminal.rs` | Prueba el comportamiento de `medir` desde la línea de comandos. |

## Informe de ejemplo

Fragmento de una ejecución de `medir -- sleep 1` en Ubuntu bajo WSL. Los valores dependen del proceso y del sistema.

```text
Muestra: t=1 ms | CPU=— | RSS=828 KiB
Muestra: t=102 ms | CPU=0.0 % | RSS=8108 KiB
```

Resumen de esa misma ejecución:

```text
Alcance: proceso lanzado y sus hilos (excluye procesos hijos)
Pausa de muestreo: 100 ms
RSS máxima observada: 8108 KiB
Tiempo real: 1.012716477s
Código de salida: 0
```

## Descargas

El código fuente de la primera versión estable está disponible en la [etiqueta v1.0.0](https://github.com/Pachitogame/medir/tree/v1.0.0). Para generar el ejecutable, sigue los pasos de compilación.

## Uso de IA durante el desarrollo

El código de la herramienta ha sido construido por mí como parte de mi aprendizaje de Rust y de la medición del uso de CPU y memoria de los procesos en Linux.

He utilizado ChatGPT como apoyo para crear pruebas, obtener información sobre bibliotecas, depurar errores y preparar la documentación y la presentación del repositorio en GitHub.

Durante el proceso también he recibido orientación sobre arquitectura y ejemplos de código, que he revisado e integrado. La implementación y las comprobaciones de funcionamiento las he realizado yo.

## Licencia

Este proyecto se distribuye bajo la licencia MIT.
