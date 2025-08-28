

# Linux environment setup

Risc0 at this momment is designed to work on Linux, thus for those who work on windows or switch between it, Linux as a docker container will be a nice option.

### Create Image and Container
```
docker build -t ubuntu-zkdev .
docker create --name zkdev-container -v .:/home/zkdev/project -it ubuntu-zkdev bash
```

### Run
```
docker start zkdev-container
```

### Setup necessary stuff
```
docker exec -it --user root zkdev-container bash
apt update
apt install curl build-essential pkg-config libssl-dev -y
exit
```

### Run and enter the shell
```
docker exec -it zkdev-container bash
-- Alternative: docker attach zkdev-container
```

### Stop
```
docker stop zkdev-container
```

### Remove Image and Container
```
docker rm zkdev-container
docker image rm ubuntu-zkdev
```

# Rust and Risc Zero - Setup

1. Install [Rust](https://www.rust-lang.org/learn/get-started) and add it to the environment. 

    *Example*:
    ```
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
    . "$HOME/.cargo/env"
    ```
2. Install [Risc Zero](https://dev.risczero.com/api/zkvm/install) and add it to the environment.

    *Example*:
    ``` 
    curl -L https://risczero.com/install | bash
    source "/home/zkdev/.profile"
    rzup install
    ```

# Compilining and running

```
cargo build -p host
./target/debug/host
```

