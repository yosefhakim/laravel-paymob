# Security Policy

## Reporting a Vulnerability

If you discover a security vulnerability in `laravel-paymob`, please do **not** open a public issue.
Instead, report it privately via GitHub Security Advisories on this repository so we can review and patch it before public disclosure.

## Production Checklist

- Always test with Paymob Sandbox (Test Mode) keys before switching to Live keys.
- Always verify incoming Paymob webhook callbacks using `verify_transaction_hmac` before fulfilling orders.
