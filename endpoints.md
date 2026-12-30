# HTTP API

## GET /v1/server/manifest

Returns the active season using the shared v1 ManifestResponse.
[Example response](tests/fixtures/manifest-pack.json).

Add a stable `season_id` to the season's `season.toml` to enable `seasonId`,
`packRevision` and `files`. For Forge, `mod_loader = "forge"` selects the
download path and `loader_version = "47.2.0"` specifies the profile version.
Existing configurations without these additions retain the original response.

At startup the service reads the top-level JAR files in the season's mods
directory. Each file has a relative path, byte size and SHA-256. An empty
array means no mods. The revision covers Minecraft, Java, loader path and
version, and sorted file metadata. The legacy SHA-1 aggregate `modsHash`
remains available. Publish the matching ZIP separately and restart the service
after changing the season.

# Planned endpoints

## GET /api/v1/server/status

Returns current status information about the server in JSON format

```json
{
  "online": true,
  "players": 7,
  "max\_players": 30,
  "motd": "Ephimeria — выживание с модами",
  "version": "1.20.1"
}
```

## GET /api/v1/launcher/version

Returns information about latest launcher release

```json
{
  "version": "0.2.0",
  "hash": "sha256:...",
  "release\_notes": "Добавлено автообновление, исправлена авторизация"
}
```

## GET /api/v1/launcher/download

Hosts latest launcher to be downloaded.

# Endpoints to be implemented later, just ideas

## Endpoints for authorization, so only authorized user can use protected enpoints like RCON commands

## POST /api/v1/server/command

RCON command for authorized only
