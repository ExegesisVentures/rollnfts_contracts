docker build -t coreum-cored .

docker stop coreum-cored-container
docker rm coreum-cored-container

   docker run -d --name coreum-cored-container \
     -p 26656:26656 -p 26657:26657 -p 9090:9090 -p 9091:9091 -p 1317:1317 -p 6060:6060 -p 26660:26660 \
     -v /Users/macbook/Desktop/preciousken/coreum-rust-contract--staunch-:/app \
     coreum-cored

docker exec -it coreum-cored-container /bin/bash