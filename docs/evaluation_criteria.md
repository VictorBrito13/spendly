# Requerimientos para entrega de proyecto integrador

## GENERALES

| Requerimiento | Calificación |
| :--- | :--- |
| El proyecto cuenta con un objetivo alcanzable, es decir, que resuelve alguna problemática o conlleva alguna innovación. | |
| La aplicación cuenta con un backend, un frontend y conexión a base de datos. | |
| El proyecto está montado en AWS dentro de un EC2. | |
| La app cuenta con un contexto de seguridad [1]. | |
| La app cuenta con módulos funcionales repartidos entre los diferentes roles con sus respectivas funcionalidades. | |
| La app cuenta al menos con un usuario SuperAdmin con CRUDS de catálogos principales para alimentar la app. | |
| La app cuenta con un mínimo de 2 roles para el sistema. | |
| La app cuenta con una interfaz funcional y atractiva (UI/UX) [2]. | |
| Los 3 proyectos cuentan con sus respectivos pipelines de test y prod. | |
| Los pipelines y los webhooks están correctamente configurados para desplegar lo correspondiente. | |
| Los 3 proyectos cuentan con su lac de forma correcta y bien configurada [3]. | |
| Los 3 proyectos están montados en HTTP dentro del EC2 sin salida a internet por el host [4]. | |
| Se tiene configurado un dominio por medio de DuckDNS apuntando a la IP del EC2 | |
| Se tiene la configuración de entorno para generar un certbot para renovación de certificados SSL | |
| Se tiene la configuración de entorno para generar un proxy inverso y levantar HTTPS | |
| Todos los proyectos son accesibles desde afuera por medio del dominio y HTTPS [5]. | |

## EN MATERIA

| Requerimiento | Calificación |
| :--- | :--- |
| El EC2 cuenta con la infraestructura necesaria para montar los proyectos (Jenkins, Docker, git) | |
| Los 3 proyectos están montados y desplegados dentro del EC2 con docker. | |

## OPCIONALES (puntos extra)

| Requerimiento | Calificación |
| :--- | :--- |
| El frontend de la app es una PWA [6] | |

## NO FUNCIONALES

| Criterio | Descripción |
| :--- | :--- |
| 1 | Todo proyecto debe estar corriendo bajo HTTPS. |
| 2 | No es válido reciclar proyectos de integradoras pasadas. |
| 3 | El repositorio debe tener un historial creíble de desarrollo. |
| 4 | Se debe de respetar el flujo de despliegue dentro del repositorio [7]. |
| 5 | Las variables de entorno de los proyectos y las credenciales de GitHub se deben de manejar como "credentials" dentro de Jenkins |

## CLÁUSULAS

| Cláusula | Descripción |
| :--- | :--- |
| [1] | El proyecto debe contar con inicio de sesión, validación de datos de entrada, validación de roles y permisos, tokens de seguridad y demás mecánicas para permitir una app segura. |
| [2] | El diseño de la app debe ser consistente en cuanto a diseño y bastante accesible y usable para los usuarios, evitando dar tantas vueltas o realizar muchos pasos para efectuar alguna acción. |
| [3] | Los proyectos deben contar con sus respectivos Dockerfiles, Jenkinsfile, docker-compose.yml, .env, etc. |
| [4] | No deben estar expuestos los puertos de los contenedores en el host, es decir, en las reglas de entrada en el grupo de seguridad del EC2. Los únicos puertos accesibles desde fuera serán el 8080 para Jenkins, 80 para HTTP, 443 para HTTPS y un único puerto 3306 para MySQL. |
| [5] | Esta configuración se tendrá que realizar con el proxy inverso para generar una sola configuración HTTPS para todas las apps. |
| [6] | La PWA primordialmente debe permitir la instalación en los dispositivos y controlar el modo OFFLINE indicando en la interfaz que se está fuera de línea. |
| [7] | El flujo previsto es: main (subida inicial y de ahí, ya no se toca) -> develop ---[PR]---> test ---[PR]---> prod. |

---
*Gestión del Proceso de Desarrollo de Software | Septiembre - Diciembre 2026*
