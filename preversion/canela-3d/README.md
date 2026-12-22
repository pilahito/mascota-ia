# MascotaIA · Canela 3D experimental

Esta preversión adapta un personaje para un runtime 3D existente de MascotaIA. Requiere una compilación que acepte las opciones de modelos GLB indicadas abajo. No contiene un ejecutable ni un instalador. La versión estable v0.11.0 permanece intacta. No se presupone que el ejecutable estable admita estos argumentos. Los minijuegos siguen en pruebas y se distribuyen por separado del modelo.

## Probar sin instalar

Extrae el paquete en una carpeta independiente. Desde su raíz, indica en RUNTIME la ruta de tu ejecutable 3D compatible. El ejemplo de Linux crea un directorio de estado temporal. Cierra la demo para terminar.

```sh
RUNTIME=/ruta/al/ejecutable-3d
estado=$(mktemp -d) || exit 1
XDG_STATE_HOME="$estado" "$RUNTIME" --modelos "$PWD/modelos" --pet zorrita --x 350 --demo --pasivo
```

El archivo modelos/zorrita.glb usa colores lineales glTF. Si el renderizador antiguo imprime directamente los valores lineales en pantalla y los colores quedan oscuros, crea una copia específica para ese lector. No la uses en visores glTF estándar. La opción se niega a sobrescribir destinos existentes.

```sh
mkdir -p compat
python3 -B glb_canela.py modelos/zorrita.glb --legacy-srgb compat/zorrita.glb
XDG_STATE_HOME="$estado" "$RUNTIME" --modelos "$PWD/compat" --pet zorrita --x 350 --demo --pasivo
```

La conversión solo afecta a RGB y a la marca del perfil. No cambia el alfa ni el bloque binario. Los accesorios y casas requieren los recursos del runtime. En el runtime probado, la carpeta `Casas/` (con nordica.glb, japandi.glb y minimalista.glb) debe encontrarse junto a `modelos/` y `compat/`; crea un enlace a las casas de tu instalación 3D existente. `Atrezzo/` es opcional, también junto a estas carpetas. No se incluyen recursos privados ni se cambia la instalación estable.

## Regenerar y comprobar

Con Python 3.10 o posterior y Blender 4.3.2, desde esta carpeta y con un ZIP original de confianza. Usa un destino nuevo. El importador solo extrae el archivo Blender en un directorio temporal. Al finalizar la exportación, asigna explícitamente baseColorFactor por nombre de material aunque el exportador lo haya omitido. Rechaza materiales desconocidos para evitar aceptar una paleta incorrecta. Se simuló la omisión de colores en pruebas. La compatibilidad con otros exportadores, incluido Blender 5.3.1, requiere verificación en cada versión.

```sh
python3 -B test_canela.py -v
python3 -B glb_canela.py modelos/zorrita.glb
blender -b --factory-startup -Y --python-exit-code 1 -P verificar.py -- modelos/zorrita.glb
blender -b --factory-startup -Y --python-exit-code 1 -P importar.py -- "The chibi ninjas.zip" nueva.glb
blender -b --factory-startup -Y --python-exit-code 1 -P verificar.py -- nueva.glb
```

El validador de Blender mide movimiento de vértices en cinco instantes por clip. Canela tiene 45 huesos, ocho mallas, altura aproximada de 0,85 m, eje vertical +Y y frente +Z. El anfitrión controla el desplazamiento y el giro durante Paseo. Los nueve gestos son Reposo, Paseo, Saludo, Siesta, Trabajando, Espera, Error, Celebrar y Lluvia. Siesta y Lluvia son gestos de cabeza.

El importador también admite reconstruir localmente un perfil opcional desde una copia propia de «the chibis.zip» de dokuro. Sustituye el ZIP de entrada y el nombre de salida. El paquete incluye únicamente el modelo de Canela. El perfil opcional es fan art y debe mantenerse en uso privado.

## Créditos

Canela adapta [The chibi ninjas](http://www.blendswap.com/blends/view/67100), de **dokuro**, publicado el 15 de marzo de 2013 bajo [Creative Commons Atribución 3.0](https://creativecommons.org/licenses/by/3.0/). Consulta también BLENDSWAP_LICENSE.txt. La adaptación de MascotaIA selecciona las piezas de la zorrita, omite las armas, cambia los materiales, corrige jerarquías y pies, añade animaciones y convierte a GLB. Conserva la atribución al redistribuir el modelo.

