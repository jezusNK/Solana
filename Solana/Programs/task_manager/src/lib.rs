use anchor_lang::prelude::*; 
// Importa todas las herramientas necesarias de Anchor para trabajar con Solana

declare_id!("Fg6PaFpoGXkYsidMpWxTWqozExample1111111111111111111"); 
// ID único del programa en Solana (se genera al hacer build/deploy)

#[program] 
// Macro que indica que este módulo contiene las instrucciones del programa
pub mod gestor_tareas {
    use super::*; // Importa structs, enums y demás definidos fuera del módulo

    ////////////////////// Crear Lista //////////////////////
    /*
    Crea una cuenta tipo PDA donde se almacenará la lista de tareas del usuario.

    La PDA depende de:
        * Wallet del usuario
        * Program ID
        * Un string ("lista")

    Parámetros:
        * nombre -> nombre de la lista de tareas
    */
    pub fn crear_lista(ctx: Context<NuevaLista>, nombre: String) -> Result<()> {
        let owner = ctx.accounts.owner.key(); 
        // Obtiene la clave pública del usuario que ejecuta la transacción

        ctx.accounts.lista.set_inner(ListaTareas {
            owner, // Se guarda el dueño de la lista
            nombre, // Nombre de la lista
            tareas: Vec::new(), // Inicializa el vector de tareas vacío
        });

        Ok(()) // Transacción exitosa
    }

    ////////////////////// Crear (Agregar tarea) //////////////////////
    /*
    Agrega una nueva tarea a la lista.

    Parámetros:
        * titulo -> nombre de la tarea
        * prioridad -> nivel de importancia (ej: 1-5)
    */
    pub fn agregar_tarea(
        ctx: Context<ModificarLista>,
        titulo: String,
        prioridad: u8,
    ) -> Result<()> {

        require!(
            ctx.accounts.lista.owner == ctx.accounts.owner.key(),
            ErrorCode::NoEresOwner
        );
        // Validación de seguridad:
        // Solo el dueño de la lista puede modificarla

        let tarea = Tarea {
            titulo, // Nombre de la tarea
            prioridad, // Nivel de prioridad
            completada: false, // Por defecto no está completada
        };

        ctx.accounts.lista.tareas.push(tarea);
        // Inserta la nueva tarea en el vector

        Ok(())
    }

    ////////////////////// Read //////////////////////
    /*
    Muestra todas las tareas en el log de la transacción
    */
    pub fn ver_tareas(ctx: Context<ModificarLista>) -> Result<()> {
        msg!("Tareas: {:#?}", ctx.accounts.lista.tareas);
        // Imprime el contenido completo del vector de tareas

        Ok(())
    }

    ////////////////////// Update //////////////////////
    /*
    Marca una tarea como completada.

    Parámetros:
        * titulo -> nombre de la tarea a actualizar
    */
    pub fn completar_tarea(ctx: Context<ModificarLista>, titulo: String) -> Result<()> {

        let tareas = &mut ctx.accounts.lista.tareas;
        // Referencia mutable al vector de tareas

        for i in 0..tareas.len() {
        // Recorre todo el vector por índice

            if tareas[i].titulo == titulo {
            // Si encuentra la tarea con ese nombre

                tareas[i].completada = true;
                // Cambia su estado a completada

                msg!("Tarea '{}' completada", titulo);
                // Mensaje de confirmación

                return Ok(());
            }
        }

        Err(ErrorCode::TareaNoExiste.into())
        // Error si no encontró la tarea
    }

    ////////////////////// Delete //////////////////////
    /*
    Elimina una tarea por su nombre.

    Parámetros:
        * titulo -> nombre de la tarea
    */
    pub fn eliminar_tarea(ctx: Context<ModificarLista>, titulo: String) -> Result<()> {

        let tareas = &mut ctx.accounts.lista.tareas;
        // Referencia mutable al vector

        for i in 0..tareas.len() {
            if tareas[i].titulo == titulo {

                tareas.remove(i);
                // Elimina la tarea del vector

                msg!("Tarea '{}' eliminada", titulo);

                return Ok(());
            }
        }

        Err(ErrorCode::TareaNoExiste.into())
        // Error si la tarea no existe
    }
}

////////////////////// ERRORES //////////////////////
/*
Define los errores personalizados del programa
*/
#[error_code]
pub enum ErrorCode {

    #[msg("No eres el propietario")]
    NoEresOwner,
    // Error cuando alguien intenta modificar una lista que no le pertenece

    #[msg("La tarea no existe")]
    TareaNoExiste,
    // Error cuando no se encuentra la tarea
}

////////////////////// CUENTA PRINCIPAL //////////////////////
/*
Define la cuenta que se almacenará en la blockchain
*/
#[account]
#[derive(InitSpace)]
// InitSpace calcula automáticamente el tamaño necesario
pub struct ListaTareas {

    owner: Pubkey,
    // Dirección pública del dueño de la lista

    #[max_len(50)]
    nombre: String,
    // Nombre de la lista (máximo 50 caracteres)

    #[max_len(20)]
    tareas: Vec<Tarea>,
    // Vector de tareas (máximo 20 tareas)
}

////////////////////// STRUCT SECUNDARIO //////////////////////
/*
Struct interno que representa cada tarea
(No es una cuenta en blockchain)
*/
#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace, Debug, PartialEq)]
pub struct Tarea {

    #[max_len(50)]
    titulo: String,
    // Nombre de la tarea

    prioridad: u8,
    // Nivel de prioridad (0-255)

    completada: bool,
    // Estado de la tarea (true = terminada, false = pendiente)
}

////////////////////// CONTEXTOS //////////////////////
/*
Define las cuentas necesarias para ejecutar instrucciones
*/

#[derive(Accounts)]
pub struct NuevaLista<'info> {

    #[account(mut)]
    pub owner: Signer<'info>,
    // Usuario que paga la transacción y firma

    #[account(
        init,
        payer = owner,
        space = ListaTareas::INIT_SPACE + 8,
        // Espacio necesario para almacenar la cuenta

        seeds = [b"lista", owner.key().as_ref()],
        // Define la PDA usando un string + wallet

        bump
        // Ajusta automáticamente la PDA
    )]
    pub lista: Account<'info, ListaTareas>,
    // Cuenta que almacenará la lista

    pub system_program: Program<'info, System>,
    // Programa necesario para crear cuentas en Solana
}

#[derive(Accounts)]
pub struct ModificarLista<'info> {

    pub owner: Signer<'info>,
    // Usuario que ejecuta la instrucción

    #[account(mut)]
    pub lista: Account<'info, ListaTareas>,
    // Cuenta que se va a modificar
}
