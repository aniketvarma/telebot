use std::sync::Arc;

use dotenv;
use img2pdf::img2pdf_from_bytes;
use teloxide::dispatching::UpdateFilterExt;
use teloxide::dptree;
use teloxide::net::Download;
use teloxide::utils::command::BotCommands;
use teloxide::{RequestError, prelude::*};
use tokio::io::AsyncWriteExt;
use teloxide::types::InputFile; 

#[derive(BotCommands, Clone)]
#[command(
    description = "These commands are supported:",
    rename_rule = "lowercase"
)]
enum Command {
    #[command(description = "Start the bot")]
    Start,

    #[command(description = "Stop the bot")]
    Stop,

    #[command(description = "Show help information")]
    Help,
}

async fn command_handler(bot: Bot, msg: Message, cmd: Command) -> ResponseResult<()> {
    match cmd {
        Command::Start => {
            bot.send_message(msg.chat.id, "Welcome Bot started").await?;
        }

        Command::Stop => {
            bot.send_message(msg.chat.id, "Bot stopped").await?;
        }

        Command::Help => {
            bot.send_message(msg.chat.id, Command::descriptions().to_string())
                .await?;
        }
    }

    Ok(())
}

async fn image_handler(bot: Bot, msg: Message) -> ResponseResult<()> {
    // Check if the message contains photos
    if let Some(photos) = msg.photo() {
        // Select the largest photo size
        let largest = photos.last().unwrap();

        // Get file metadata from Telegram
        let file = bot.get_file(largest.file.id.clone()).await?;
        
        // Create a unique filename for the image
        let filename = format!("photo_{}.jpg", msg.id);
        
        // Create the file for writing the downloaded image
        let mut dst = tokio::fs::File::create(&filename)
            .await
            .map_err(|e| RequestError::from(Arc::new(e)))?;
        
        // Download the photo to the file
        bot.download_file(&file.path, &mut dst).await?;

        // Read the image data into memory
        let image_data = tokio::fs::read(&filename)
            .await
            .map_err(|e| RequestError::from(Arc::new(e)))?;
        
        // Convert the image data to PDF bytes
        let pdf_data = img2pdf_from_bytes(&image_data)
            .map_err(|e| RequestError::from(Arc::new(e)))?;

        // Create a unique filename for the PDF
        let pdf_filename = format!("photo_{}.pdf", msg.id);
        
        // Create the PDF file for writing
        let mut pdf_file = tokio::fs::File::create(&pdf_filename)
            .await
            .map_err(|e| RequestError::from(Arc::new(e)))?;
        
        // Write the PDF data to the file
        pdf_file.write_all(&pdf_data)
            .await
            .map_err(|e| RequestError::from(Arc::new(e)))?;
        
        // Send a confirmation message
        bot.send_message(msg.chat.id, format!("Converted image to PDF: {}", pdf_filename))
            .await?;
        
        // Send the PDF document
        bot.send_document(msg.chat.id, InputFile::file(pdf_filename.clone()))
            .await?;

        // Clean up: remove the temporary image file
        tokio::fs::remove_file(&filename)
            .await
            .map_err(|e| RequestError::from(Arc::new(e)))?;
        
        // Clean up: remove the temporary PDF file
        tokio::fs::remove_file(&pdf_filename)
            .await
            .map_err(|e| RequestError::from(Arc::new(e)))?;
    }

    Ok(())
}

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();

    let bot: Bot = Bot::from_env();

    pretty_env_logger::init();

    log::info!("Starting bot...");

    let handler = dptree::entry()
        .branch(
            Update::filter_message()
                .filter_command::<Command>()
                .endpoint(command_handler),
        )
        .branch(
            Update::filter_message()
                .filter(|msg: Message| msg.photo().is_some())
                .endpoint(image_handler),
        );

    Dispatcher::builder(bot, handler)
        .enable_ctrlc_handler()
        .build()
        .dispatch()
        .await;
}
