

# Linux environment setup

Risc0 at this momment is designed to work on Linux, thus for those who work on windows or switch between it linux as a docker container will be a nice 

### Create Image and Container
```
docker build -t ubuntu-zkdev .
docker create --name zkdev-container -v .:/home/zkdev/project -it ubuntu-zkdev bash
```

### Run
```
docker start zkdev-container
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
