/*
 * Example PAC file
 * All traffic is routed directly (no proxy).
 */

function FindProxyForURL(url, host) {
    host = host.toLowerCase();

    // Google
    if (
        host === "google.com" ||
        dnsDomainIs(host, ".google.com") ||
        host === "gstatic.com" ||
        dnsDomainIs(host, ".gstatic.com") ||
        host === "googleapis.com" ||
        dnsDomainIs(host, ".googleapis.com")
    ) {
        return "DIRECT";
    }

    // GitHub
    if (
        host === "github.com" ||
        dnsDomainIs(host, ".github.com") ||
        host === "githubusercontent.com" ||
        dnsDomainIs(host, ".githubusercontent.com") ||
        host === "githubassets.com" ||
        dnsDomainIs(host, ".githubassets.com")
    ) {
        return "DIRECT";
    }

    // npm
    if (
        host === "npmjs.com" ||
        dnsDomainIs(host, ".npmjs.com") ||
        host === "npmjs.org" ||
        dnsDomainIs(host, ".npmjs.org")
    ) {
        return "DIRECT";
    }

    // Local domains
    if (
        isPlainHostName(host) ||
        dnsDomainIs(host, ".local") ||
        dnsDomainIs(host, ".localhost")
    ) {
        return "DIRECT";
    }

    // Default: no proxy
    return "DIRECT";
}
