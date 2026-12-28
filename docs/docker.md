# Docker images

Every Phera release publishes two images for `linux/amd64` and `linux/arm64`
to the GitHub Container Registry:

| Image | Use it for |
| --- | --- |
| `ghcr.io/gijsrommers/phera:<tag>` | Running an application: Phera on `debian:bookworm-slim` |
| `ghcr.io/gijsrommers/phera:<tag>-sdk` | Build stages: the same image plus `git` and `ssh`, running as root |

| Tag | Points at |
| --- | --- |
| `0.2.0` | That exact release |
| `0.2` | The newest `0.2.x` release |
| `latest` | The newest stable release |
| `0.2.0-alpha.1` | That exact prerelease |
| `alpha`, `beta`, `rc` | The newest prerelease on that channel |

Each tag has an SDK twin with `-sdk` added: `0.2-sdk`, `latest-sdk`,
`alpha-sdk`. From 1.0.0 on, a major tag such as `1` is published as well.
Images start with the first release after v0.1.0.

```sh
docker run --rm ghcr.io/gijsrommers/phera --version
docker run --rm -p 8080:8080 -v "$PWD":/app ghcr.io/gijsrommers/phera serve public
```

## What the runtime image contains

- **Phera** at `/usr/local/bin/phera`, with its licences in
  `/usr/share/doc/phera`. The binary links only glibc. TLS, PCRE2, SQLite,
  ICU data and the time zone database are built in, so the image adds only
  `ca-certificates` (TLS peers are verified against them) and `tini`.
- **`ENTRYPOINT ["/usr/bin/tini", "--", "phera"]`**: arguments are Phera
  commands. `docker run IMAGE --version`, `docker run IMAGE artisan migrate`
  and `docker run IMAGE serve app.php` all work. Use `--entrypoint sh` for a
  shell.
- **`CMD ["serve", "public"]`**: serves `/app/public`, where Laravel and
  Symfony keep their front controller.
- **`WORKDIR /app`**, owned by the `phera` user (uid and gid 1000), which the
  image runs as. Copy your application with `COPY --chown=phera:phera`.
- **`ENV PORT=8080`** and `EXPOSE 8080`. When `PORT` is set, `phera serve`
  listens on every interface at that port, so a platform that sets `PORT`
  (Cloud Run, Fly.io, Heroku, Render) works without changes. `--listen` wins
  over `PORT`.

### Signals, logs and health

- `docker stop` sends SIGTERM. `phera serve` stops accepting connections and
  lets requests in flight finish, then exits with status 0. Docker kills the
  container after 10 seconds; raise that with `--stop-timeout` (Compose:
  `stop_grace_period`) if your requests can run longer.
- `tini` is PID 1. It reaps processes that PHP code starts, and lets
  `phera run` and workers such as `artisan queue:work` stop on SIGTERM; a
  process running as PID 1 would ignore it until Docker kills it.
- The server writes its log to stdout and stderr. For Laravel set
  `LOG_CHANNEL=stderr`; for Symfony log to `php://stderr`.
- `phera serve --health /healthz` answers that path with `200 ok` without
  running PHP. Point an HTTP probe at it (Kubernetes `httpGet`, a load
  balancer health check). The image has no `curl`, so it sets no
  `HEALTHCHECK`.
- One worker thread runs per CPU the container may use, as limited by
  `--cpus` or a CPU quota. Set `--workers N` to choose.

## Your application on Phera

Each example is a `Dockerfile` in the root of the project. Add a
`.dockerignore` so local dependencies and secrets stay out of the image:

```gitignore
.git
.env
vendor
node_modules
var
storage/logs
```

### A `Phera\Http\Router` API

```php
<?php // app.php
require __DIR__ . '/vendor/autoload.php';

use Phera\Http\{Router, Request};

return (new Router())
    ->get('/', fn() => 'Hello from Phera')
    ->get('/users/{id}', fn(Request $r) => ['id' => $r->param('id')]);
```

```dockerfile
# syntax=docker/dockerfile:1
FROM ghcr.io/gijsrommers/phera:0.2-sdk AS build
WORKDIR /app
COPY composer.json composer.lock ./
RUN --mount=type=cache,target=/root/.cache/phera \
    phera install --locked --no-dev --no-scripts
COPY . .
RUN phera dump-autoload -o --no-dev

FROM ghcr.io/gijsrommers/phera:0.2
COPY --from=build --chown=phera:phera /app /app
CMD ["serve", "--health", "/healthz", "app.php"]
```

Without Composer dependencies, one stage is enough:

```dockerfile
FROM ghcr.io/gijsrommers/phera:0.2
COPY --chown=phera:phera . /app
CMD ["serve", "app.php"]
```

### Laravel 13

```dockerfile
# syntax=docker/dockerfile:1
FROM ghcr.io/gijsrommers/phera:0.2-sdk AS build
WORKDIR /app
COPY composer.json composer.lock ./
RUN --mount=type=cache,target=/root/.cache/phera \
    phera install --locked --no-dev --no-scripts
COPY . .
# Writes the optimised class map and runs Laravel's package discovery.
RUN phera dump-autoload -o --no-dev

FROM ghcr.io/gijsrommers/phera:0.2
COPY --from=build --chown=phera:phera /app /app
ENV APP_ENV=production \
    LOG_CHANNEL=stderr
CMD ["serve", "--health", "/healthz", "public"]
```

Pass `APP_KEY` and the database settings at run time, not in the image:

```sh
docker build -t my-app .
docker run --rm -p 8080:8080 -e APP_KEY=base64:... -e DB_CONNECTION=mysql \
  -e DB_HOST=db -e DB_DATABASE=app -e DB_USERNAME=app -e DB_PASSWORD=... my-app
docker run --rm -e APP_KEY=base64:... my-app artisan migrate --force
```

`phera serve` boots Laravel once per worker and starts every request from
that booted state; see
[Boot once, fork every request](../README.md#-boot-once-fork-every-request).
Run `artisan config:cache` when the container starts, if at all, not in the
image: it reads the environment. Build front-end assets in a Node stage and
copy `public/build` into the final image.

### Symfony 7.4

```dockerfile
# syntax=docker/dockerfile:1
FROM ghcr.io/gijsrommers/phera:0.2-sdk AS build
WORKDIR /app
ENV APP_ENV=prod APP_DEBUG=0
COPY composer.json composer.lock ./
RUN --mount=type=cache,target=/root/.cache/phera \
    phera install --locked --no-dev --no-scripts
COPY . .
RUN phera dump-autoload -o -a --no-dev \
    && phera bin/console cache:warmup

FROM ghcr.io/gijsrommers/phera:0.2
COPY --from=build --chown=phera:phera /app /app
ENV APP_ENV=prod APP_DEBUG=0
CMD ["serve", "--health", "/healthz", "public"]
```

Keep the committed `.env` (Symfony reads it for defaults) and pass
`APP_SECRET` and `DATABASE_URL` at run time. With `symfony/runtime`, Phera
sets `APP_RUNTIME` to its own runtime and boots the kernel once per worker.

### Ahead-of-time images

On Linux x86-64 and AArch64, `phera build` produces a native executable by
default. Build for the same architecture as the final stage. Keep the same
project root and copy the application files, including public assets and any
files read at run time.

```dockerfile
# In the SDK stage, after copying the application and installing dependencies
RUN phera build --no-dev --verify

FROM ghcr.io/gijsrommers/phera:0.2
COPY --from=build --chown=phera:phera /app /app
ENTRYPOINT ["/usr/bin/tini", "--", "/app/var/phera/app"]
CMD ["serve", "public"]
```

The build needs `/proc/self/maps` and `/proc/self/exe`. The package needs
`/proc/self/exe` and executable memory mappings at run time. To use the
standard Phera entry point and a bytecode image instead, explicitly select
`--phb` (`--no-native` and `--bytecode` are aliases).

```dockerfile
RUN phera build --phb --no-dev --verify

FROM ghcr.io/gijsrommers/phera:0.2
COPY --from=build --chown=phera:phera /app /app
CMD ["serve", "--image", "var/phera/app.phb", "public"]
```

## Building the images yourself

From a checkout, `docker build` compiles Phera from source (a release build
with fat LTO: give Docker several GB of memory and expect a long first build):

```sh
docker build -t phera .                   # runtime image
docker build -t phera:sdk --target sdk .  # SDK image
```

The release workflow does not compile again. It puts the Linux release
archives in `dist/` and packs them:

```sh
docker buildx build --platform linux/amd64,linux/arm64 \
  --build-arg PHERA_BINARY=release --build-arg PHERA_VERSION=0.2.0 .
```
