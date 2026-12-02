# egui transparent window test

[![Build](https://github.com/roldyoran/egui-transparent-window-test/actions/workflows/build.yml/badge.svg)](https://github.com/roldyoran/egui-transparent-window-test/actions/workflows/build.yml)

Ventana de prueba con `egui` + `eframe`: ventana normal con título y botones,
fondo del área cliente 100% transparente y la imagen `preevolucion.png`
centrada a un máximo de 1000x1000.

- Rust + `egui` (sin webview, sin Electron).
- Ventana normal con barra de título (`egui transparent window test`),
  botones de minimizar/maximizar/cerrar y fondo transparente
  (`ViewportBuilder::with_transparent` + `clear_color` a cero).
- Imagen embebida con `include_bytes!` y **decodificada con el crate `image`**:
  egui/eframe 0.37 no traen loader de PNG por defecto y `Image::from_bytes`
  muestra el icono de advertencia; aquí la textura se sube a mano con
  `Context::load_texture`, sin depender de loaders implícitos.
- Imagen centrada con tope de 1000x1000 de lado: no crece al maximizar.
- Lógica de encaje (`geometry.rs`) y decodificación (`assets.rs`) puras y
  con tests.

## Requisitos

- Windows 10 1903 o superior (x86_64).

## Instalación

Este repositorio **no se compila en local**: el único verificador es GitHub
Actions.

1. Haz push a `main` (o lanza el workflow `Build` a mano).
2. Abre la pestaña **Actions → Build → último run → Artifacts**.
3. Descarga `egui-transparent-window-test-windows-x86_64` y descomprime
   `egui-transparent-window-test.exe`.

> `cargo build --release` ya produce el binario final. El `.exe` usa el
> subsistema de Windows: al abrirlo **no** aparece una ventana de consola.

## Uso

- La imagen aparece centrada en una ventana normal de 1000x1000.
- **Mover:** barra de título o botón izquierdo sobre la imagen.
- **Botones:** minimizar, maximizar y cerrar en la barra de título.
- **Cerrar:** botón X o tecla `Esc`.
- **Redimensionar:** la imagen se reencaja manteniendo su proporción, sin
  superar los 1000 px de lado.

## Estructura

```text
src/
├── main.rs      arranque: solo configura y corre eframe
├── lib.rs       composición de módulos
├── app.rs       ventana transparente + imagen centrada (textura explícita)
├── assets.rs    decodificación PNG pura con tests (sin ventana)
├── config.rs    constantes (título, tamaños, tope de imagen, PNG embebido)
├── config.rs    constantes (título, tamaños, imagen embebida)
└── geometry.rs  encaje puro con tests (TDD, se verifica en Actions)
assets/
└── preevolucion.png  imagen mostrada (1500x1500)
```

## Metodología

TDD ligero: la geometría (`fit_size`, `centered_origin`) y las constantes
tienen tests unitarios en el mismo módulo. No se compila en local; `cargo fmt`,
`cargo clippy` y `cargo test` corren en GitHub Actions.

## Licencia

MIT — ver [LICENSE](LICENSE).
