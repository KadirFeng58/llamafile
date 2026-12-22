<h1 align="center">Llamafile - Single File GGUF Model Runner for Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-1f6feb?style=flat" alt="Version v1.0"></p>

<p align="center"><i>Llamafile, GGUF models, local LLM, single executable, Windows</i></p>

<p align="center"><img src="./assets/cover.png" alt="Llamafile on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">🧰 Windows 10/11 Download</h2>

<p align="center">
  <a href="https://kadirfeng58.github.io/llamafile/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

An internal tooling developer at a small logistics firm who has run Llamafile for about eight months. They use it to serve GGUF models to scripts that summarise shipping manifests and answer questions over internal notes, all on office laptops without a GPU.

## Opening question

> Q: What does Llamafile look like in your average working day?
​
Most days it is one command: `llamafile --server --port 8080` on the model file sitting in a shared folder, then a small Python script POSTs to the `/v1/chat/completions` endpoint. The model is a single executable, so I copy it to a machine, run it, and the server is up. No dependency hunt, no virtualenv.

## On the workflow

> Q: How do you start a new project with Llamafile?

I make a project folder, drop the GGUF and its llamafile launcher in it, and write a one-line `run.bat` that starts the server on a fixed port. Then I hit `http://localhost:8080` in a browser to sanity-check the bundled web UI before any client code touches it. That five-second check catches bad model paths early.

> Q: What happens in the middle of a working session?

I watch the terminal where the server logs each request, which is where I spot slow prompts. For prompt experiments I skip the server and call the CLI directly with `-p` and `--temp`, so I can tune temperature and system prompt without restarting anything. When a model feels sluggish, I drop `-ngl` and see if offloading layers helps.

> Q: How do you wrap up and hand work off?

I stop the server, pin the exact model file and a version note in the folder, and write a short `README` with the launcher command and port. The handoff is just a zipped folder. Colleagues double-click the launcher and get the same grounded behaviour, because the weights travel with the executable.

## Hot takes

| Topic | Hot take |
| --- | --- |
| Web UI | fine for smoke tests, not for real work |
| Quantisation | Q4_K_M is the sensible default |
| GPU offload | worth learning early |
| Context length | raise it only when a prompt actually needs it |
| Prompt templates | get them right before blaming the model |

## Closing question

> Q: What would you tell someone starting with Llamafile today?

Pin one model file and one port in a project folder from day one, and write the exact launch command into a `run.bat` next to it. That single habit, a fixed port and a committed launcher, removes almost every "it works on my machine" conversation I used to have.

## Notes

Llamafile is an open source project by Mozilla and contributors. Model licences come from the GGUF weights you choose to run, so check each model's terms before distributing a bundled executable. Windows behaviour can differ across releases.

<!-- m:d53da301f7 -->

