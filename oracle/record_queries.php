<?php
declare(strict_types=1);

// Calls each method of each repository of the shop with values of the
// database, and writes the calls and their results.
// record_queries.php CORE OUT

[, $core, $out] = $argv;
require "$core/vendor/autoload.php";
error_reporting(E_ALL & ~E_USER_DEPRECATED & ~E_DEPRECATED);
(new Symfony\Component\Dotenv\Dotenv())->bootEnv("$core/.env", 'prod');

use Doctrine\ORM\QueryBuilder;
use Sylius\Component\Core\Model as Core;

$kernel = new App\Kernel('prod', false);
$kernel->boot();
$container = $kernel->getContainer();
$manager = $container->get('doctrine.orm.entity_manager');
$metadata = $manager->getMetadataFactory();

/** The names that code of the methods has, for the data of one order. */
function context(int $number): array
{
    global $manager;
    $orders = $manager->getRepository(Core\Order::class)->findBy([], ['id' => 'ASC']);
    $order = $orders[[0, 1, 7][$number]];
    $item = $order->getItems()->first();
    $product = $item->getVariant()->getProduct();
    $payment = $order->getPayments()->first() ?: null;
    $shipment = $order->getShipments()->first() ?: null;

    return [
        'channel' => $order->getChannel(),
        'customer' => $order->getCustomer(),
        'customerId' => (string) $order->getCustomer()->getId(),
        'channelId' => $order->getChannel()->getId(),
        'channelCode' => $order->getChannel()->getCode(),
        'orderId' => $order->getId(),
        'cartId' => $order->getId(),
        'tokenValue' => $order->getTokenValue(),
        'orderToken' => $order->getTokenValue(),
        'number' => $order->getNumber(),
        'paymentId' => $payment?->getId(),
        'shipmentId' => $shipment?->getId(),
        'product' => $product,
        'productId' => $product->getId(),
        'productCode' => $product->getCode(),
        'slug' => $product->getTranslation('en_US')->getSlug(),
        'taxon' => $product->getMainTaxon(),
        'menuTaxon' => [$order->getChannel()->getMenuTaxon(), null, $product->getMainTaxon()][$number],
        'taxonId' => $product->getMainTaxon()?->getId(),
        'taxonCode' => $product->getMainTaxon()?->getCode(),
        'parentCode' => $product->getMainTaxon()?->getParent()?->getCode() ?? 'none',
        'channelPricingId' => $item->getVariant()->getChannelPricings()->first()->getId(),
        'channelPricing' => $item->getVariant()->getChannelPricings()->first(),
        'promotionId' => $number + 1,
        'promotionCode' => $manager->find(Core\Promotion::class, $number + 1)?->getCode() ?? 'none',
        'associationId' => $number + 1,
        'locale' => ['en_US', 'de_DE', 'xx'][$number],
        'limit' => [3, 2, null][$number],
        'count' => [3, 2, 50][$number],
        'email' => $order->getCustomer()->getEmail(),
        'token' => 'none',
        'hash' => 'none',
        'hostname' => $order->getChannel()->getHostname() ?? 'localhost',
        'firstCurrencyCode' => 'USD',
        'secondCurrencyCode' => 'EUR',
        'factoryName' => ['offline', 'paypal', 'none'][$number],
        'choiceKey' => 'none',
        'terminalDate' => new DateTime(['2100-01-01', '2000-01-01', '2100-01-01'][$number]),
        'startDate' => new DateTime(['2000-01-01', '2050-01-01', '2000-01-01'][$number]),
        'endDate' => new DateTime('2100-01-01'),
        'date' => new DateTime(['2100-01-01', '2000-01-01', '2050-01-01'][$number]),
        'coupon' => $manager->getRepository(Core\PromotionCoupon::class)->findOneBy([]),
        'orderStates' => [[], ['new'], ['cancelled']][$number],
        'excludes' => [[], [$product->getCode()], null][$number],
        'zones' => array_slice($manager->getRepository(Sylius\Component\Addressing\Model\Zone::class)->findAll(), 0, $number),
        'states' => ['new'],
        'sorting' => [[], ['id' => 'desc'], []][$number],
        'criteria' => [],
        'orderItemUnits' => $item->getUnits()->toArray(),
        'groupBy' => [['year' => 'YEAR(o.checkoutCompletedAt) AS year'],
            ['year' => 'YEAR(o.checkoutCompletedAt) AS year', 'month' => 'MONTH(o.checkoutCompletedAt) AS month'],
            ['year' => 'YEAR(o.checkoutCompletedAt) AS year', 'week' => 'WEEK(o.checkoutCompletedAt) AS week', 'day' => 'DAY(o.checkoutCompletedAt) AS day']][$number],
        'since' => new DateTime(['2000-01-01', '2050-01-01', '2000-01-01'][$number]),
        'codeLength' => [5, 14, 2][$number],
        'prefix' => [null, null, 'CHRISTMAS'][$number],
        'suffix' => [null, null, 'SA'][$number],
        'localeCode' => ['en_US', 'de_DE', 'xx'][$number],
        'objectId' => (string) $order->getShippingAddress()->getId(),
        'address' => $order->getShippingAddress(),
        'type' => 'country',
        'scope' => [null, 'all', 'tax'][$number],
        'members' => array_slice($manager->getRepository(Sylius\Component\Addressing\Model\Zone::class)->findAll(), 0, $number + 1),
        'catalogPromotion' => $manager->find(Core\CatalogPromotion::class, $number + 1),
        'paymentRequest' => $manager->getRepository(Sylius\Component\Payment\Model\PaymentRequest::class)->findOneBy([]),
        'payment' => $payment,
        'paymentMethod' => $payment?->getMethod(),
        'action' => 'capture',
        'latestChannelPricingLogEntryId' => $manager->getRepository(Core\ChannelPricingLogEntry::class)->findOneBy(['channelPricing' => $item->getVariant()->getChannelPricings()->first()], ['id' => 'DESC'])?->getId() ?? 0,
        'includeAllDescendants' => 1 === $number,
        'optimizeForSmallResults' => false,
    ];
}

$contexts = array_map(context(...), [0, 1, 2]);
$contexts[0]['hash'] = (string) $contexts[0]['paymentRequest']->getId();

/** The value of a parameter, or an exception without one. */
function argument(ReflectionParameter $parameter, string $entity, int $number): mixed
{
    global $manager, $contexts;
    $name = $parameter->getName();
    $entities = $manager->getRepository($entity)->findBy([], [], 3);
    $own = $entities[$number] ?? $entities[0] ?? null;
    $context = $contexts[$number];
    $read = static function (string $method) use ($own) {
        try {
            return $own && method_exists($own, $method) ? $own->$method() : null;
        } catch (Throwable) {
            return null;
        }
    };
    switch ($name) {
        case 'id':
            foreach (['payment' => 'paymentId', 'shipment' => 'shipmentId', 'order' => 'orderId'] as $part => $known) {
                if (str_ends_with(strtolower($entity), $part)) {
                    return $context[$known];
                }
            }

            $item = $manager->find(Core\Order::class, $context['orderId'])->getItems()->first();
            $value = match ($entity) {
                Core\OrderItem::class => $item->getId(),
                Core\OrderItemUnit::class => $item->getUnits()->first()->getId(),
                Core\ProductVariant::class => $item->getVariant()->getId(),
                default => $read('getId'),
            };

            return 'string' === (string) $parameter->getType() ? (string) $value : $value;
        case 'code':
            if (Core\ProductVariant::class === $entity && 1 === $parameter->getDeclaringFunction()->getNumberOfParameters() - 1) {
                return $manager->find(Core\Order::class, $context['orderId'])->getItems()->first()->getVariant()->getCode();
            }

            return $read('getCode') ?? 'none';
        case 'codes':
            return array_map(static fn ($one) => $one->getCode(), array_slice($entities, 0, $number + 1));
        case 'ids':
            return array_map(static fn ($one) => $one->getId(), array_slice($entities, 0, $number + 1));
        case 'name':
            return $read('getName') ?? 'none';
        case 'phrase':
            return ['s', substr((string) $read('getName'), 0, 4), 'none'][$number];
        case 'limit':
            return $context['limit'] ?? ($parameter->allowsNull() ? null : 10);
    }
    if (array_key_exists($name, $context)) {
        $value = $context[$name];
        if (null !== $value && 'string' === ltrim((string) $parameter->getType(), '?') && is_int($value)) {
            return (string) $value;
        }

        return $value ?? ($parameter->allowsNull() || !$parameter->hasType() ? null : throw new LogicException("no $name"));
    }
    if ($parameter->isDefaultValueAvailable()) {
        return $parameter->getDefaultValue();
    }
    throw new LogicException("no value for $name");
}

/** A value as JSON, an entity by its class and identifier. */
function show(mixed $value, bool $isArgument = false): mixed
{
    global $manager, $metadata;
    if ($value instanceof DateTimeInterface) {
        return ['date' => $value->format('c')];
    }
    if ($value instanceof Symfony\Component\Uid\AbstractUid) {
        return ['uuid' => (string) $value];
    }
    if ($value instanceof QueryBuilder) {
        $query = $value->getQuery();
        $parameters = [];
        foreach ($value->getParameters() as $parameter) {
            $parameters[(string) $parameter->getName()] = show($parameter->getValue());
        }

        return ['dql' => $query->getDQL(), 'sql' => $query->getSQL(), 'parameters' => (object) $parameters,
            'result' => show($query->setMaxResults(30)->getResult())];
    }
    if ($value instanceof Pagerfanta\Pagerfanta) {
        return ['paginator' => $value->getNbResults(), 'page' => show(iterator_to_array($value->getCurrentPageResults()))];
    }
    if (is_object($value) && !$metadata->isTransient(Doctrine\ORM\Proxy\DefaultProxyClassNameResolver::getClass($value))) {
        $class = $manager->getClassMetadata($value::class);

        return ['entity' => $class->getName(), 'id' => array_map(show(...), $class->getIdentifierValues($value))];
    }
    if ($value instanceof Traversable) {
        $value = iterator_to_array($value);
    }
    if (is_array($value)) {
        $shown = array_map(static fn ($one) => show($one, $isArgument), $value);

        return array_is_list($value) ? $shown : ['map' => $shown];
    }

    return is_object($value) ? ['object' => $value::class] : $value;
}

$cases = [];
$skipped = [];
foreach ($container->getServiceIds() as $id) {
    if (!str_starts_with($id, 'sylius.repository.') || str_contains($id, '.tree.') || str_contains($id, 'nested_tree')) {
        continue;
    }
    $repository = $container->get($id);
    if (!$repository instanceof Doctrine\ORM\EntityRepository) {
        continue;
    }
    $entity = $repository->getClassName();
    if ($manager->getClassMetadata($entity)->isMappedSuperclass) {
        continue;
    }
    $calls = [
        ['count', [[]]],
        ['findBy', [[], ['id' => 'DESC'], 3, 1]],
        ['findOneBy', [[], ['id' => 'ASC']]],
    ];
    if (!$manager->getClassMetadata($entity)->hasField('id')) {
        $calls = [['count', [[]]]];
    }
    if (Core\AdminUser::class === $entity) {
        $calls[] = ['findOneByEmail', [$manager->getRepository($entity)->findOneBy([])->getEmail()]];
    }
    foreach ((new ReflectionClass($repository))->getMethods(ReflectionMethod::IS_PUBLIC) as $method) {
        $class = $method->getDeclaringClass()->getName();
        if (!str_starts_with($class, 'Sylius\\') || $method->isConstructor() || in_array($method->getName(), ['add', 'remove'], true)) {
            continue;
        }
        foreach ([0, 1, 2] as $number) {
            $arguments = [];
            try {
                foreach ($method->getParameters() as $parameter) {
                    $arguments[] = argument($parameter, $entity, $number);
                }
            } catch (LogicException $error) {
                $skipped[] = "$id::{$method->getName()} {$error->getMessage()}";
                continue;
            }
            $call = [$method->getName(), $arguments];
            if (!in_array($call, $calls, false)) {
                $calls[] = $call;
            }
        }
    }
    foreach ($calls as [$method, $arguments]) {
        try {
            $result = ['value' => show($repository->$method(...$arguments))];
        } catch (Throwable $error) {
            $result = ['error' => [$error::class, $error->getMessage()]];
        }
        $cases[] = ['repository' => $id, 'method' => $method, 'arguments' => array_map(show(...), $arguments), ...$result];
    }
}
$flags = JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR | JSON_PRESERVE_ZERO_FRACTION;
file_put_contents($out, json_encode($cases, $flags) . "\n");
echo count($cases), " calls\n", implode("\n", array_unique($skipped)), "\n";
