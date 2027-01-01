//! The HTTP exceptions of the kernel, which the code of the shop throws,
//! extends and catches.
//!
//! Upstream: symfony/http-kernel Exception

use php_class::prelude::*;

const NAMESPACE: &str = r"Symfony\Component\HttpKernel\Exception\";
const HTTP: &str = r"Symfony\Component\HttpKernel\Exception\HttpException";
const INTERFACE: &str = r"Symfony\Component\HttpKernel\Exception\HttpExceptionInterface";

/// The arguments of the exceptions after their own.
const ARGUMENTS: &str =
    "string $message = '', ?\\Throwable $previous = null, int $code = 0, array $headers = []";

/// The exceptions with the same arguments, each with its status code.
const PLAIN: [(&str, i64); 21] = [
    ("BadRequest", 400),
    ("PaymentRequired", 402),
    ("AccessDenied", 403),
    ("NotFound", 404),
    ("NotAcceptable", 406),
    ("RequestTimeout", 408),
    ("Conflict", 409),
    ("Gone", 410),
    ("LengthRequired", 411),
    ("PreconditionFailed", 412),
    ("ContentTooLarge", 413),
    ("UnsupportedMediaType", 415),
    ("RangeNotSatisfiable", 416),
    ("ExpectationFailed", 417),
    ("UnprocessableEntity", 422),
    ("Locked", 423),
    ("FailedDependency", 424),
    ("TooEarly", 425),
    ("PreconditionRequired", 428),
    ("UnavailableForLegalReasons", 451),
    ("NotImplemented", 501),
];

/// Those with an argument for a header: the argument, the header and the
/// status code.
const WITH_HEADER: [(&str, &str, &str, i64); 4] = [
    ("Unauthorized", "string $challenge", "WWW-Authenticate", 401),
    ("MethodNotAllowed", "array $allow", "Allow", 405),
    (
        "TooManyRequests",
        "int|string|null $retryAfter = null",
        "Retry-After",
        429,
    ),
    (
        "ServiceUnavailable",
        "int|string|null $retryAfter = null",
        "Retry-After",
        503,
    ),
];

/// Registers the classes, each after its parent.
pub fn declare() {
    Class::new(HTTP)
        .extends("RuntimeException")
        .implements(&[INTERFACE])
        .property("private int $statusCode")
        .property("private array $headers = []")
        .method(
            "__construct(int $statusCode, string $message = '', ?\\Throwable $previous = null, array $headers = [], int $code = 0)",
            |this, args| {
                this.set("statusCode", args[0].clone())?;
                this.set("message", args[1].clone())?;
                this.set("previous", args[2].clone())?;
                this.set("headers", args[3].clone())?;
                this.set("code", args[4].clone())?;
                Ok(Value::Null)
            },
        )
        .getter("getStatusCode(): int", "statusCode")
        .getter("getHeaders(): array", "headers")
        .setter("setHeaders(array $headers): void", "headers")
        .register();
    for (name, status) in PLAIN {
        Class::new(&format!("{NAMESPACE}{name}HttpException"))
            .extends(HTTP)
            .method(&format!("__construct({ARGUMENTS})"), move |this, args| {
                let [message, previous, code, headers] = args else {
                    return Ok(Value::Null);
                };
                let status = status.into();
                this.call_of(
                    HTTP,
                    "__construct",
                    &[&status, message, previous, headers, code],
                )
            })
            .register();
    }
    for (name, argument, header, status) in WITH_HEADER {
        Class::new(&format!("{NAMESPACE}{name}HttpException"))
            .extends(HTTP)
            .method(
                &format!("__construct({argument}, {ARGUMENTS})"),
                move |this, args| {
                    let [value, message, previous, code, headers] = args else {
                        return Ok(Value::Null);
                    };
                    let headers = with_header(headers, header, value)?;
                    let status = status.into();
                    this.call_of(
                        HTTP,
                        "__construct",
                        &[&status, message, previous, &headers, code],
                    )
                },
            )
            .register();
    }
}

/// `$headers` with the header that the exception's own argument gives: a
/// list of methods for `Allow`, and no header for an empty time.
fn with_header(headers: &Value, name: &str, value: &Value) -> Outcome {
    let Value::Array(headers) = headers else {
        return Ok(headers.clone());
    };
    let mut headers = headers.clone();
    if let Value::Array(methods) = value {
        let methods: Result<Vec<String>, Thrown> =
            methods.iter().map(|(_, method)| method.text()).collect();
        let methods = methods?.join(", ").to_ascii_uppercase();
        headers.insert(name, Value::from(methods));
    } else if name != "Retry-After" || value.is_truthy() {
        headers.insert(name, value.clone());
    }
    Ok(headers.into())
}
