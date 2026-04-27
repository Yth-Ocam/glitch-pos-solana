use anchor_lang::prelude::*;

declare_id!("2M63cAnchUACdY1mTiNcQUTmmGuVCvGAYVHTV4d4eW9J");

#[program]
pub mod glitch_pos {
    use super::*;

    pub fn create_categoria(ctx: Context<CrearCategoria>, nombre: String) -> Result<()> {
        let categoria = &mut ctx.accounts.categoria;
        let owner = *ctx.accounts.owner.key;
        let bump = ctx.bumps.categoria;

        categoria.set_inner(Categoria {
            owner,
            nombre,
            producto_count: 0, 
            productos: Vec::new(),
            bump,
        });

        msg!("Categoria Creada");
        Ok(())
    }

    pub fn add_producto(ctx: Context<AddProducto>, nombre: String, precio: u64, stock: u64) -> Result<()> {
        let categoria = &mut ctx.accounts.categoria;
        let new_product = Producto {
            nombre: nombre.clone(),
            precio,
            stock,
        };

        categoria.productos.push(new_product);
        categoria.producto_count += 1; // Suma directa
        
        msg!("Producto añadido: {} con precio {}", nombre, precio);
        Ok(())
    }  

    pub fn actualizar_producto(
        ctx: Context<ActualizarInventario>, 
        nombre: String, 
        nuevo_precio: Option<u64>, 
        nuevo_stock: Option<u64>
    ) -> Result<()> {
        let categoria = &mut ctx.accounts.categoria;
        let productos = &mut categoria.productos;

        for i in 0..productos.len() {
            if productos[i].nombre == nombre {
                if let Some(precio) = nuevo_precio {
                    productos[i].precio = precio;
                }
                if let Some(stock_adicional) = nuevo_stock {
                    productos[i].stock += stock_adicional; // Suma directa
                }
                msg!("Producto {} actualizado correctamente.", nombre);
                return Ok(());
            }
        }
        Err(error!(ErrorCode::ProductNotFound))
    }

    pub fn consultar_producto(ctx: Context<ConsultarInventario>, nombre: String) -> Result<()> {
        let productos = &ctx.accounts.categoria.productos;

        for i in 0..productos.len() {
            if productos[i].nombre == nombre {
                msg!("--- Producto Encontrado ---");
                msg!("Nombre: {}", productos[i].nombre);
                msg!("Precio: {}", productos[i].precio);
                msg!("Stock Actual: {}", productos[i].stock);
                return Ok(());
            }
        }
        Err(error!(ErrorCode::ProductNotFound))
    }
    
    pub fn ver_todo_el_inventario(ctx: Context<ConsultarInventario>) -> Result<()> {
        let categoria = &ctx.accounts.categoria;
        msg!("Inventario de la categoría: {}", categoria.nombre);
        for producto in categoria.productos.iter() {
            msg!("- {}: Precio {}, Stock {}", producto.nombre, producto.precio, producto.stock);
        }
        Ok(())
    }

    pub fn proceso_venta(ctx: Context<ProcesoVenta>, nombre: String, cantidad: u64) -> Result<()> {
        let productos = &mut ctx.accounts.categoria.productos;

        for i in 0..productos.len() {
            if productos[i].nombre == nombre {
                if productos[i].stock < cantidad {
                    return Err(error!(ErrorCode::InsuficienteStock));
                }
                productos[i].stock -= cantidad; // Resta directa
                msg!("Venta simulada exitosa: {} unidades de {}", cantidad, nombre);
                return Ok(()); 
            }
        }
        Err(error!(ErrorCode::ProductNotFound))
    }

    pub fn eliminar_producto(ctx: Context<EliminarProducto>, nombre: String) -> Result<()> {
        let categoria = &mut ctx.accounts.categoria;
        let products = &mut categoria.productos;

        for i in 0..products.len() {
            if products[i].nombre == nombre {
                products.remove(i);
                categoria.producto_count -= 1; // Resta directa
                msg!("Producto {} eliminado!", nombre);
                return Ok(());
            }
        }
        Err(error!(ErrorCode::ProductNotFound))
    }
}

// --- ESTRUCTURAS DE DATOS ---

#[account]
pub struct Categoria {
    pub owner: Pubkey,
    pub nombre: String,
    pub producto_count: u16,
    pub productos: Vec<Producto>,
    pub bump: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Default)]
pub struct Producto {
    pub nombre: String,
    pub precio: u64,
    pub stock: u64,
}

// --- CONTEXTOS (CUENTAS) ---

#[derive(Accounts)]
#[instruction(nombre: String)]
pub struct CrearCategoria<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        init,
        payer = owner,
        space = 8 + 32 + 64 + 2 + (4 + (64 + 8 + 8) * 20) + 1, 
        seeds = [b"category", owner.key().as_ref(), nombre.as_bytes()],
        bump
    )]
    pub categoria: Account<'info, Categoria>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct AddProducto<'info> {
    #[account(mut, has_one = owner)]
    pub categoria: Account<'info, Categoria>,
    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct ActualizarInventario<'info> {
    #[account(mut, has_one = owner)]
    pub categoria: Account<'info, Categoria>,
    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct ConsultarInventario<'info> {
    pub categoria: Account<'info, Categoria>, 
}

#[derive(Accounts)]
pub struct ProcesoVenta<'info> {
    #[account(mut)]
    pub categoria: Account<'info, Categoria>,
    pub comprador: Signer<'info>,
}

#[derive(Accounts)]
pub struct EliminarProducto<'info> {
    #[account(mut, has_one = owner)]
    pub categoria: Account<'info, Categoria>,
    pub owner: Signer<'info>,
}

// --- ERRORES ---

#[error_code]
pub enum ErrorCode {
    #[msg("El producto no existe en el inventario.")]
    ProductNotFound,
    #[msg("No hay suficiente stock para completar la venta.")]
    InsuficienteStock,
}