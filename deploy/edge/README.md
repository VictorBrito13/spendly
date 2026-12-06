# Edge on this EC2

The EC2 already has the shared nginx + certbot edge:

```text
/home/ubuntu/environments/
  docker-compose.yml          nginx + certbot containers
  nginx/default.conf          edge config (server blocks per domain)
  certbot/conf                Let's Encrypt state (mounted at /etc/letsencrypt)
  certbot/www                 ACME webroot
```

- Domain: `victorbrito.duckdns.org` (certificate already issued and renewed by
  the `certbot` container every 12 h).
- nginx publishes 80/443 and reaches apps through `host.docker.internal`.
- Routing is by prefix on the same host. The existing `/pmng` practice stays;
  the three course projects use the whiteboard prefixes:

| Prefix | Project | Repo | Host ports (suggested) |
| --- | --- | --- | --- |
| `/pro-1` + `/pro-1-api` | **Spendly** | `github.com/VictorBrito13/spendly` | 3001 / 8081 |
| `/pro-2` + `/pro-2-api` | **MiMandado** | `github.com/GaelCast9/MiMandado` | 3002 / 8082 |
| `/pro-3` + `/pro-3-api` | **cafe-nube** | `github.com/LaloAleman18/cafe-nube.git` | 3003 (serves `/api` too) |

`deploy/edge/apps.locations.conf` has pro-1 active and pro-2/pro-3 as
templates. Paste the ones you need inside the HTTPS server block of
`~/environments/nginx/default.conf`, then:

```bash
docker exec nginx nginx -t
docker exec nginx nginx -s reload
```

Spendly is served at `https://victorbrito.duckdns.org/pro-1` and its API at
`/pro-1-api/...`. The app stack publishes 3001/8081 on the host; the security
group keeps those ports unreachable from the internet.
