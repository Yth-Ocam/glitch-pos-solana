# Glitch POS - Solana Project

Este es un sistema de **Punto de Venta (POS)** y control de inventario desarrollado para el negocio **Glitch**. El programa permite gestionar categorías de productos, controlar el stock y procesar ventas de forma segura en la blockchain de Solana.

## 🚀 Características
- **Gestión de Categorías:** Permite agrupar productos (ej: Snacks, Bebidas, Crepizzas).
- **Control de Inventario:** Funciones para añadir, actualizar y eliminar productos.
- **Seguridad:** Solo el dueño de la categoría (`owner`) puede realizar modificaciones.
- **Venta Sencilla:** Sistema de descuento de stock automatizado por cada venta.

## 🛠️ Tecnologías utilizadas
- **Rust**: Lenguaje de programación de alto rendimiento.
- **Anchor Framework**: El estándar para desarrollar contratos inteligentes en Solana.
- **Solana Devnet**: Desplegado y probado en la red de pruebas de Solana.

## 🔑 Program ID
La dirección del contrato en Devnet es:
`Ae92qJ2Rgxooarh7Tot6HNKRL6tVfCwqH5W4EZ72WN7c`

## 📖 Instrucciones de uso
El contrato cuenta con todas las funciones necesarias para la operación de Glitch:

1. **`create_categoria`**: Crea una nueva categoría (ej. "Snacks Importados") vinculada a tu wallet.
2. **`add_producto`**: Registra un nuevo producto con su nombre, precio y stock inicial.
3. **`actualizar_producto`**: Permite modificar el precio o aumentar el stock de un producto existente.
4. **`consultar_producto`**: Busca un producto específico por su nombre y muestra sus detalles en los logs.
5. **`ver_todo_el_inventario`**: Despliega la lista completa de productos registrados en la categoría.
6. **`proceso_venta`**: Realiza una venta descontando la cantidad solicitada del stock actual.
7. **`eliminar_producto`**: Quita permanentemente un producto del inventario de la categoría.

Nota técnica: El sistema utiliza una arquitectura de PDAs basada en el nombre de la categoría y la wallet del dueño, lo que permite que cada usuario gestione sus propios espacios de inventario de forma independiente y segura.
