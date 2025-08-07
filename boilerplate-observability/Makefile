all: build run

new:
	cargo new --name hello-rust .

build:
	docker build -t hello-rust .

run:
	docker run -p 8080:8080 hello-rust

# Docker Compose commands
up:
	docker-compose up -d

down:
	docker-compose down

restart:
	docker-compose restart

logs:
	docker-compose logs

logs-follow:
	docker-compose logs -f

status:
	docker-compose ps

# Combined commands
compose-build:
	docker-compose build

compose-up: compose-build up

clean:
	docker-compose down --rmi all --volumes --remove-orphans