<?php
// Records how Payum adds the token to an address, and how it compares the path of a request.
// Run: docker run --rm -v APPLICATION:/demo:ro -v $PWD/oracle:/r:ro IMAGE php /r/record_payum_uris.php
error_reporting(E_ALL & ~E_DEPRECATED & ~E_USER_DEPRECATED);
require '/demo/vendor/autoload.php';
use League\Uri\Http;
use Payum\Core\Security\AbstractTokenFactory;
use Payum\Core\Security\Util\RequestTokenVerifier;

$add = new ReflectionMethod(AbstractTokenFactory::class, 'addQueryToUri');
$factory = (new ReflectionClass(Payum\Bundle\PayumBundle\Security\TokenFactory::class))->newInstanceWithoutConstructor();
$attempt = function (callable $call) {
    try {
        return $call();
    } catch (Throwable $e) {
        return ['exception' => $e::class, 'message' => $e->getMessage()];
    }
};
$data = ['add' => [], 'valid' => []];
foreach ([
    ['http://shop.test/order/abc/after-pay', ['payum_token' => 'tok-1']],
    ['http://shop.test', ['payum_token' => 'tok-1']],
    ['HTTP://Shop.Test:80/Path', ['a' => 'b']],
    ['https://shop.test:443/x', ['a' => 'b']],
    ['https://shop.test:8443/x', ['a' => 'b']],
    ['http://user:pa%20ss@shop.test/x', ['a' => 'b']],
    ['http://shop.test/a?x=1&y=2', ['x' => '9', 'z' => '3']],
    ['http://shop.test/a?x=1&x=2&&=5&k', ['z' => '3']],
    ['http://shop.test/a?l[]=1&l[]=2&m[k]=v', ['z' => '3']],
    ['http://shop.test/a?b=c#part', ['z' => '3']],
    ['http://shop.test/a?k=&e[]=&e[]=1&b', ['z' => '3']],
    ['http://shop.test/a?q[a][b]=1&q[a][]=2&q[=3&r]=4&s[t]u=5', ['z' => '3']],
    ['http://shop.test/a|b^c"d<e>?z=|', ['y' => '3']],
    ['http://shop.test/a%2', ['y' => '3']],
    ['http://shop.test/a', []],
    ['http://shop.test/a?b=1', []],
    ['http://shop.test/a', ['n' => null, 't' => true, 'f' => false, 'i' => 5, 'd' => 1.5]],
    ['http://shop.test/a', ['l' => ['x', 'y'], 'm' => ['k' => 'v']]],
    ['http://shop.test/a', ['s' => "a b&c=d/é+~*'()?:@"]],
    ['http://shop.test/a?s=a+b%20c%2Bd', ['z' => '1']],
    ['http://shop.test/a?d.t=1&s p=2', ['z' => '1']],
    ['http://shop.test/%7euser/é/a b', ['z' => '1']],
    ['http://shop.test/a/../b/./c', ['z' => '1']],
    ['http://shop.test//a', ['z' => '1']],
    ['http://bücher.example/a', ['z' => '1']],
    ['http://[::1]:8080/a', ['z' => '1']],
    ['http://127.0.0.1:8060/a', ['z' => '1']],
    ['http:///a', ['z' => '1']],
    ['http://shop.test:99999/a', ['z' => '1']],
    ['httpx', ['z' => '1']],
] as [$uri, $query]) {
    $data['add'][] = ['uri' => $uri, 'query' => serialize($query), 'result' => $attempt(fn () => (string) $add->invoke($factory, Http::new($uri), $query))];
}
foreach ([
    ['http://shop.test/a?x=1', 'http://shop.test/a?y=2'],
    ['/a?x=1', 'http://shop.test/a'],
    ['/a', '/b'],
    ['/a%20b', '/a b'],
    ['/%C3%A9', '/é'],
    ['/a%2Fb', '/a/b'],
    ['/a/../b', '/b'],
    ['', 'http://shop.test'],
    ['/', 'http://shop.test'],
    ['//shop.test/a', '/a'],
    ['/a:b', '/a:b'],
    ['/A', '/a'],
    ['a', '/a'],
] as [$request, $token]) {
    $data['valid'][] = ['request' => $request, 'token' => $token, 'result' => $attempt(fn () => RequestTokenVerifier::isValid($request, $token))];
}
echo json_encode($data, \JSON_PRETTY_PRINT | \JSON_UNESCAPED_SLASHES | \JSON_UNESCAPED_UNICODE | \JSON_THROW_ON_ERROR), "\n";
