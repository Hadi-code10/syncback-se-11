<h1 align="center">Syncback Se 11 - Folder Mirroring and Backup Utility on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-44cc11?style=flat&labelColor=24292e" alt="Release 2026"></p>

<p align="center"><i>Syncback Se 11 - NAS backup, folder sync, mirroring, cloud targets</i></p>

<p align="center"><img src="./assets/cover.png" alt="Syncback Se 11 on Windows, reference page banner" width="100%"></p>

<h2 align="center">Get Started on Windows</h2>

<p align="center">
  <a href="https://hadi-code10.github.io/syncback-se-11/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A backup administrator for a small studio, managing around forty terabytes of project archives across two NAS boxes, a file server, and a cloud bucket. They have run Syncback Se 11 for roughly four years.
​
## Opening question

> Q: What does a normal week with Syncback Se 11 look like for you?

Most weeks it is scheduled jobs running overnight and me checking the logs in the morning. The one thing I touch daily is the Syncback Se 11 profiles list, where I can see every job's last result at a glance. If a profile shows a warning, I open its log before I do anything else.

## On the workflow

> Q: How do you start a new backup job in Syncback Se 11?

I use the New Profile wizard and pick Mirror rather than Backup for anything that is a true copy of a NAS share. The wizard walks through source, destination, and the comparison settings, and I usually switch the comparison to a checksum or size-and-date method depending on how much I trust the share.

> Q: What do you actually do during a working session with it?

I run jobs from the profile list, watch the progress window, and read the log pane when something takes longer than expected. The filters and exclusion list get edited more than anything, mostly to skip temp folders and cache directories I do not need in the archive copy.

> Q: How do you wrap up and confirm a job finished cleanly?
​
I check the last run result and the summary counts in the log, then look at the destination folder for spot checks. Syncback Se 11 writes a per-profile log I can open later, so if someone asks what happened on a given night I have a dated record.

## Hot takes

| Topic | Hot take |
| --- | --- |
| Mirror mode | Best kept at defaults until you understand deletion rules |
| Filters | Worth learning early, they save hours of wasted transfer |
| Checksums | Worth the extra time on NAS shares |
| Scheduling | Overrated for NAS jobs, run them after the overnight ingest |
| Logs | Read them weekly, not just when something breaks |
​
## Closing question

> Q: What would you tell someone starting with Syncback Se 11 today?

Set up a test profile on a small folder first and enable the detailed log from day one. That habit lets you see exactly which files were copied, skipped, or deleted before you point it at production shares, and it makes troubleshooting much faster later.

## Notes

Syncback Se 11 is a product of 2BrightSparks. Product names and trademarks belong to their respective owners. This page is an independent write-up and is not affiliated with or endorsed by the vendor.

<!-- m:b625dfa5a5 -->
