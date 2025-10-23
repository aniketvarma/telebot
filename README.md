# Telebot

A Telegram bot built with Rust using the Teloxide library. This bot can handle commands and convert images to PDF.

## Features

- Responds to basic commands: `/start`, `/stop`, `/help`
- Downloads images from messages and converts them to PDF
- Sends the converted PDF back to the user
- Cleans up temporary files after processing

## Installation

1. Clone the repository:
   ```bash
   git clone <repository-url>
   cd telebot
   ```

2. Install dependencies:
   ```bash
   cargo build
   ```

3. Create a `.env` file in the project root with your Telegram bot token:
   ```
   TELOXIDE_TOKEN=your_bot_token_here
   ```

## Usage

Run the bot:
```bash
cargo run
```

Send a photo to the bot, and it will convert it to PDF and send it back.

## Dependencies

- `teloxide`: For Telegram bot API
- `tokio`: Async runtime
- `img2pdf`: For image to PDF conversion
- `dotenv`: For environment variables

## License

This project is licensed under the MIT License.