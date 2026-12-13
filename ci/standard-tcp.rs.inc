    // Native experiment only. Preserve explicit source port bindings.
    #[cfg(all(feature = "rt-tokio", not(feature = "rt-async-std")))]
    if local_address.is_none() {
        let duration = std::time::Duration::from_millis(u64::from(timeout_ms));
        if duration.is_zero() {
            return Ok(TimeoutOr::Timeout);
        }
        let connect = tokio::task::spawn_blocking(move || {
            std::net::TcpStream::connect_timeout(&remote_address, duration)
        });
        let stream = match tokio::time::timeout(duration, connect).await {
            Err(_) => return Ok(TimeoutOr::Timeout),
            Ok(Err(err)) => return Err(io::Error::other(err)),
            Ok(Ok(Err(e))) if e.kind() == io::ErrorKind::TimedOut => return Ok(TimeoutOr::Timeout),
            Ok(Ok(result)) => result?,
        };
        stream.set_nonblocking(true)?;
        stream.set_nodelay(true)?;
        return TcpStream::from_std(stream).map(TimeoutOr::Value);
    }
