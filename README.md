<img src="https://docs.ideal-postcodes.co.uk/img/sdks/rust.webp" alt="" width="72">

# ideal-postcodes

Rust client for the [Ideal Postcodes API](https://ideal-postcodes.co.uk): UK postcode and address lookup, address autocomplete, address cleansing, and email and phone number validation.

## Install

```sh
cargo add ideal-postcodes tokio --features tokio/macros,tokio/rt-multi-thread
```

## Quickstart

```rust
use ideal_postcodes::{Client, requests::Postcodes};

#[tokio::main]
async fn main() -> Result<(), ideal_postcodes::Error> {
    let client = Client::new("ak_test");
    let response = client.postcodes(Postcodes::new("BR8 7RE")).await?;
    for address in response.result.unwrap_or_default() {
        println!("{}", address.line_1.unwrap_or_default());
    }
    Ok(())
}
```

Replace `ak_test` with your API key. Each API operation is one method on `Client`, which takes the operation's request type from `requests` and returns its response type from `models`.

## Responses

Every response field is an `Option`. A field the SDK does not know, or a value of an unexpected type, is kept in the type's `extra` map, and a string value the SDK does not know is kept in its enum's `Other` variant. A change in the API never fails a call.

## Management Key

Key, usage, log, licensee and config operations need a Management Key:

```rust
let client = ideal_postcodes::Client::builder()
    .api_key("ak_test")
    .management_key("uk_test")
    .build()?;
```

The builder also sets the timeout (30 seconds by default), your application's User-Agent token and your own `reqwest::Client`.

## Features

| Feature | |
| --- | --- |
| `rustls` (default) | TLS through rustls |
| `native-tls` | TLS through the platform library (OpenSSL on Linux) |
| `rustls-no-provider` | rustls without a crypto provider, for applications that install their own |
| `blocking` | `blocking::Client`, with the same methods, for code without an async runtime |

## Minimum Rust version

1.85. Raising it is a minor release.

## Documentation

Guides and a page per endpoint: https://docs.ideal-postcodes.co.uk/docs/sdks/rust

## Feedback

Report a bug or request a feature: https://github.com/ideal-postcodes/feedback/issues

## Licence

SEE LICENSE IN LICENSE
