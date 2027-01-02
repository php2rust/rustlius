<?php
// A gateway with actions and extensions, the mask, the texts of requests and the storage in files.
// The test in crates/payum/tests/core.rs does the same.
// Run: docker run --rm -v APPLICATION:/demo:ro -v $PWD/oracle:/r:ro IMAGE php /r/record_payum_core.php
error_reporting(0);
require '/demo/vendor/autoload.php';

use Payum\Core\Action\ActionInterface;
use Payum\Core\Debug\Humanify;
use Payum\Core\Extension\Context;
use Payum\Core\Extension\ExtensionInterface;
use Payum\Core\Gateway;
use Payum\Core\Model\ArrayObject;
use Payum\Core\Reply\HttpRedirect;
use Payum\Core\Reply\HttpPostRedirect;
use Payum\Core\Request\Capture;
use Payum\Core\Request\GetHumanStatus;
use Payum\Core\Request\Sync;
use Payum\Core\Security\SensitiveValue;
use Payum\Core\Security\Util\Mask;
use Payum\Core\Storage\FilesystemStorage;

final class Log
{
    public static array $lines = [];
}

class TestModel extends ArrayObject
{
    public $id;
}

final class TestAction implements ActionInterface
{
    public function __construct(private string $does)
    {
    }

    public function execute($request): void
    {
        Log::$lines[] = 'execute '.$this->does;
        match ($this->does) {
            'throw' => throw new LogicException('from the action', 3),
            'reply' => throw new HttpRedirect('/there'),
            default => null,
        };
    }

    public function supports($request): bool
    {
        return $request instanceof Capture;
    }
}

final class TestExtension implements ExtensionInterface
{
    public function __construct(private string $does)
    {
    }

    public function onPreExecute(Context $context): void
    {
        $this->log('pre', $context);
    }

    public function onExecute(Context $context): void
    {
        $this->log('on', $context);
    }

    public function onPostExecute(Context $context): void
    {
        $this->log('post', $context);
        match ($this->does) {
            'throw' => throw new RuntimeException('from the extension', 4),
            'wrap' => throw new RuntimeException('wrapped', 5, $context->getException()),
            'chain' => throw new RuntimeException('outer', 6, new LogicException('inner', 7)),
            'forgive' => $context->setException(null),
            default => null,
        };
    }

    private function log(string $when, Context $context): void
    {
        Log::$lines[] = implode(' ', [
            $when, count($context->getPrevious()),
            $context->getAction() ? 'action' : '-',
            $context->getReply() ? $context->getReply()::class : '-',
            $context->getException() ? $context->getException()->getMessage() : '-',
        ]);
    }
}

$recorded = ['gateway' => [], 'mask' => [], 'humanify' => [], 'status' => []];
foreach (['nothing', 'throw', 'reply', 'none'] as $action) {
    foreach (['nothing', 'throw', 'wrap', 'chain', 'forgive'] as $extension) {
        foreach ([false, true] as $catchReply) {
            Log::$lines = [];
            $gateway = new Gateway();
            if ('none' !== $action) {
                $gateway->addAction(new TestAction($action));
            }
            $gateway->addExtension(new TestExtension($extension));
            $result = [];
            try {
                $reply = $gateway->execute(new Capture('model'), $catchReply);
                $result[] = $reply ? $reply::class : null;
            } catch (Throwable $e) {
                for (; $e; $e = $e->getPrevious()) {
                    $result[] = [$e::class, $e instanceof HttpRedirect ? $e->getUrl() : $e->getMessage(), $e->getCode()];
                }
            }
            $recorded['gateway'][] = [$action, $extension, $catchReply, $result, Log::$lines];
        }
    }
}
foreach ([['4111111111111111'], ['4111 1111 1111 1111'], ['abc'], [''], ['John-Doe Smith'], ['123456789', '*'], ['123456789', '*', 6], ['123456789', '', 0], ['é1234567890', 'X', 3]] as $arguments) {
    $recorded['mask'][] = [$arguments, Mask::mask(...$arguments)];
}
foreach ([new Capture('text'), new Capture(['a' => 1]), new Capture(new ArrayObject()), new Sync(null), new GetHumanStatus(5)] as $request) {
    $recorded['humanify'][] = Humanify::request($request);
}
foreach ([1, 1.5, true, 'text', null, [1], new ArrayObject()] as $value) {
    $recorded['humanify'][] = Humanify::value($value);
    $recorded['humanify'][] = Humanify::value($value, false);
}
foreach (['New', 'Captured', 'Authorized', 'Payedout', 'Refunded', 'Suspended', 'Expired', 'Canceled', 'Pending', 'Failed', 'Unknown'] as $status) {
    $request = new GetHumanStatus('m');
    $request->{'mark'.$status}();
    $recorded['status'][] = [$status, $request->getValue(), $request->{'is'.$status}(), $request->isCaptured()];
}
$reply = new HttpPostRedirect('http://shop.test/?a="b"&c', ['name' => '<v>', 'o' => 1]);
$recorded['post'] = [$reply->getContent(), $reply->getStatusCode(), $reply->getHeaders()];
$value = new SensitiveValue('secret');
$recorded['sensitive'] = [(string) $value, json_encode($value), $value->peek(), serialize(new ArrayObject())];

$folder = sys_get_temp_dir().'/payum'.bin2hex(random_bytes(4));
mkdir($folder);
$storage = new FilesystemStorage($folder, TestModel::class, 'id');
$model = $storage->create();
$model['a'] = 'b';
$storage->update($model);
$identity = $storage->identify($model);
$found = (new FilesystemStorage($folder, TestModel::class, 'id'))->find($identity);
$recorded['storage'] = [$storage->support($model), $identity->getClass(), $identity->getId() === $model->id, $found['a'], $storage->find('nothing')];
$storage->delete($model);
$recorded['storage'][] = count(glob($folder.'/*'));
echo json_encode($recorded, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR), "\n";
