FROM eclipse-temurin:21-jdk
WORKDIR /app
COPY target/spring-boot-app.jar .
EXPOSE 8080
ENTRYPOINT ["java", "-jar", "spring-boot-app.jar"]