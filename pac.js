function FindProxyForURL(url, host) {
    if (host === "example.com") {
        return "PROXY proxy.example.com:8080";
    }

    return "DIRECT";
}