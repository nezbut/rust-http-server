# My rust http server

My first project and http server on rust

## Commands

**Install requirements**:

```bash
task install
```

**Run ci checks**:

```bash
task ci # Or ci:fix for fixes
```

**Run in dev**:

```bash
task run
```

**Build for release**:

```bash
task build # build:run for build and run binary
```

## Response examples

**Root**:

```bash
curl http://localhost:3000/
{"name":"http-server","version":"0.1.0"}
```

**Create user**:

```bash
curl -X POST http://localhost:3000/users \
  -H "Content-Type: application/json" \
  -d '{"username": "nezbut"}'

{"id":"fa4aa491-1932-46eb-a72e-708631218b42","username":"nezbut"}
```

**Create user with empty username**:

```bash
curl -X POST --fail-with-body http://localhost:3000/users \
  -H "Content-Type: application/json" \
  -d '{"username": ""}'

curl: (22) The requested URL returned error: 400
{"id":"00000000-0000-0000-0000-000000000000","username":""}
```
