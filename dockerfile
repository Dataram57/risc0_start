# This file is just made to create a comfy environment to work in

FROM ubuntu:latest

# Create a new user (UID assigned automatically)
RUN useradd -m zkdev

# Set default user
USER zkdev
WORKDIR /home/zkdev
