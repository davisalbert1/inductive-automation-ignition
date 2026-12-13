<h1 align="center">Inductive Automation Ignition - SCADA & HMI Platform on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-2ea44f?style=flat" alt="Version v1.0"></p>

<p align="center"><i>Inductive Automation Ignition - SCADA software, tag-driven architecture, PLC connectivity, MES integration, HMI design</i></p>

<p align="center"><img src="./assets/cover.png" alt="Inductive Automation Ignition on Windows, reference page banner" width="100%"></p>

<h2 align="center">🪟 Windows 10/11 Download</h2>

<p align="center">
  <a href="https://davisalbert1.github.io/inductive-automation-ignition/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Inductive Automation Ignition

Inductive Automation Ignition is a SCADA, HMI, and MES platform built on a tag-driven architecture. It connects Windows clients to PLCs, SQL databases, and enterprise systems through a single unified runtime, with designers, gateways, and clients managed from one launcher.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or better |
| RAM | 4 GB | 16 GB |
| Network | 100 Mbps Ethernet to PLCs | Gigabit Ethernet, isolated control network |
| Storage | 10 GB free for gateway and projects | 50 GB SSD for logs, backups, and historian |
| Java | Bundled JRE via Ignition installer | Latest Ignition LTS release with matching JRE |

## Recipes

### Recipe 1: Connect a PLC through a new device connection

Add a Siemens or Allen-Bradley PLC so tags can be read by the gateway.

1. In the Gateway webpage, open Config > OPC UA > Device Connections and click Create new Device.
2. Select the driver (for example Allen-Bradley Logix Driver) and enter the PLC hostname or IP address.
3. Set the slot or path field, click Create New Device, then confirm status shows Connected.
4. Open the OPC Browser and expand the device tree to verify tags are visible.

**Gotcha:** The slot number is required for ControlLogix and defaults to 0, which fails silently on multi-slot racks.

### Recipe 2: Build a tag and bind it to a component

Create a memory tag and display it on a Vision window.

1. In the Designer, open the Tag Browser, right-click the provider, and choose New Tag > Memory Tag.
2. Set the data type to Float8, enter an initial value, and save the tag.
3. Drag the tag onto a Vision window to auto-create a Numeric Label bound to it.
4. Switch to Preview mode and write a new value from the tag to confirm the binding updates.

**Gotcha:** Tag edits made in the Designer stay in the local project until you save and publish, so Preview mode may show stale values.
​
### Recipe 3: Log tag history to a SQL database

Persist tag values into a historian table for trending and reports.

1. Under Config > Databases > Connections, add a SQL Server or PostgreSQL connection and test it.
2. Open the Tag Editor for a tag, enable History, and pick the database connection and a sample mode.
3. Create a Transaction Group or use the built-in Tag Historian and set the store and forward engine.
4. Open a Vision or Perspective chart and bind it to the historian path to confirm rows are written.

**Gotcha:** The historian partition defaults to a daily table split, and queries against the wrong partition return empty results.

### Recipe 4: Design a Perspective view and bind it to a session
​
Build a browser-based HMI screen in Perspective.

1. In the Designer, open a Perspective project and create a new View under the Views folder.
2. Add a Label and a LED Display component, then bind their props.value to tags via tag bindings.
3. Configure a Page in Perspective with the view as its primary view and set the session props.
4. Launch the project in a browser through the gateway URL and confirm live values render.

**Gotcha:** Perspective bindings run on the gateway, so a tag path must use the provider name exactly as configured, not an alias.

### Recipe 5: Set up alarm notification by email

Route alarms to an SMTP server when a tag enters alarm state.

1. Under Config > Alarming > Notification Profiles, create an SMTP profile with host, port, and credentials.
2. Create a Notification Pipeline and attach the SMTP profile as the delivery block.
3. In the Tag Editor, add an alarm on the tag and assign the pipeline plus a roster of recipients.
4. Trigger the alarm in Preview and confirm the email arrives and the alarm journal logs it.

**Gotcha:** Pipelines require at least one roster with a valid email contact, and an empty roster drops notifications without error.

### Recipe 6: Publish a project to a remote gateway

Deploy a finished project from the Designer to a production gateway.
​
1. In the Designer, use File > Publish Project and enter the target gateway URL and credentials.
2. Choose whether to overwrite the existing project and confirm the diff summary.
3. On the target gateway, open Config > Projects and set the newly published project as the default.
4. Open a client or browser session against the target gateway to verify the project loads.

**Gotcha:** Publishing overwrites the remote project entirely, so any gateway-side edits made after the last publish are lost.

## FAQ

### How does Ignition handle licensing across gateways and clients?

Ignition licenses are tied to the gateway and its edition, with unlimited clients and designers under a single gateway license; the trial resets every two hours until a license key is activated.

### Can I run multiple Ignition gateways on one Windows machine?

Yes, but each gateway needs its own installation directory and its own HTTP and HTTPS ports, and only one service can own a given port at a time.

### What file format does a Designer project use for import and export?

Projects export as a `.zip` archive containing the project resources and any referenced files; import the archive through the Gateway webpage under Config > Projects.

### Does Ignition support OPC UA and MQTT out of the box?

Both ship as built-in modules: the OPC UA module provides server and client functionality, and the MQTT modules add distributors and engines for broker-based messaging.

## Notes

Inductive Automation and Ignition are trademarks of Inductive Automation, LLC. Windows is a trademark of Microsoft Corporation. This page is an independent guide and is not affiliated with or endorsed by either company.

<!-- m:52aa4ae32c -->
