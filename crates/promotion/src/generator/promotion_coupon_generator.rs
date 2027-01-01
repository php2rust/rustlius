//! `PromotionCouponGenerator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Generator/PromotionCouponGenerator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Promotion\Generator\PromotionCouponGenerator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Promotion\Generator\PromotionCouponGeneratorInterface"])
        .import(&[
            r"Doctrine\Persistence\ObjectManager",
            r"Sylius\Component\Promotion\Model\PromotionInterface",
            r"Sylius\Component\Promotion\Repository\PromotionCouponRepositoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private FactoryInterface $couponFactory")
        .property("private PromotionCouponRepositoryInterface $couponRepository")
        .property("private ObjectManager $objectManager")
        .property("private GenerationPolicyInterface $generationPolicy")
        .method(
            "__construct(\
                 FactoryInterface $couponFactory, PromotionCouponRepositoryInterface \
                 $couponRepository, ObjectManager $objectManager, GenerationPolicyInterface \
                 $generationPolicy)",
            constructor,
        )
        .method(
            "generate(\
                 PromotionInterface $promotion, \
                 ReadablePromotionCouponGeneratorInstructionInterface $instruction): array",
            generate,
        )
        .method(
            "private generateUniqueCode(\
                 int $codeLength, array $generatedCoupons, ?string $prefix, ?string $suffix): \
                 string",
            generate_unique_code,
        )
        .method(
            "private isUsedCode(string $code, array $generatedCoupons): bool",
            is_used_code,
        )
        .method(
            "private assertGenerationIsPossible(\
                 ReadablePromotionCouponGeneratorInstructionInterface $instruction): void",
            assert_generation_is_possible,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("couponFactory", args[0].clone())?;
    this.set("couponRepository", args[1].clone())?;
    this.set("objectManager", args[2].clone())?;
    this.set("generationPolicy", args[3].clone())?;
    Ok(Value::Null)
}

/// `generate()`.
fn generate(this: &Value, args: &[Value]) -> Outcome {
    let promotion = &args[0];
    let instruction = &args[1];
    let mut generated_coupons = Value::from(PhpArray::new());
    this.call("assertGenerationIsPossible", &[instruction])?;
    {
        let mut i = Value::from(0);
        let amount = instruction.call("getAmount", &[])?;
        while ops::less(&i, &amount) {
            let code = this.call(
                "generateUniqueCode",
                &[
                    &instruction.call("getCodeLength", &[])?,
                    &generated_coupons,
                    &instruction.call("getPrefix", &[])?,
                    &instruction.call("getSuffix", &[])?,
                ],
            )?;
            let coupon = this.get("couponFactory")?.call("createNew", &[])?;
            coupon.call("setPromotion", &[promotion])?;
            coupon.call("setCode", &[&code])?;
            coupon.call("setUsageLimit", &[&instruction.call("getUsageLimit", &[])?])?;
            let expires_at = instruction.call("getExpiresAt", &[])?;
            coupon.call(
                "setExpiresAt",
                &[&if expires_at.is_a("DateTimeImmutable") {
                    call_static("DateTime", "createFromImmutable", &[&expires_at])?
                } else {
                    expires_at.clone()
                }],
            )?;
            coupon.call("setTrackUsage", &[&instruction.call("isTrackUsage", &[])?])?;
            php::assign(
                &mut generated_coupons,
                &[Some(code.clone())],
                coupon.clone(),
            )?;
            this.get("objectManager")?.call("persist", &[&coupon])?;
            i = ops::add(&i, &Value::from(1))?;
        }
    }
    this.get("objectManager")?.call("flush", &[])?;
    Ok(generated_coupons)
}

/// `generateUniqueCode()`.
fn generate_unique_code(this: &Value, args: &[Value]) -> Outcome {
    let code_length = &args[0];
    let generated_coupons = &args[1];
    let prefix = &args[2];
    let suffix = &args[3];
    let mut code;
    assert::null_or_range(&[
        code_length,
        &Value::from(1),
        &Value::from(40),
        &Value::from("Invalid %d code length should be between %d and %d"),
    ])?;
    loop {
        let hash = php::bin2hex(&[&php::random_bytes(&[&Value::from(20)])?])?;
        code = php::concat(&[
            prefix,
            &php::strtoupper(&[&php::substr(&[&hash, &Value::from(0), code_length])?])?,
            suffix,
        ])?;

        if !(this
            .call("isUsedCode", &[&code, generated_coupons])?
            .is_truthy())
        {
            break;
        }
    }
    Ok(code)
}

/// `isUsedCode()`.
fn is_used_code(this: &Value, args: &[Value]) -> Outcome {
    let code = &args[0];
    let generated_coupons = &args[1];
    if generated_coupons.has_item(code)? {
        return Ok(Value::from(true));
    }
    Ok(Value::from(
        !this
            .get("couponRepository")?
            .call(
                "findOneBy",
                &[&Value::from(php_array!["code" => code.clone()])],
            )?
            .is_null(),
    ))
}

/// `assertGenerationIsPossible()`.
fn assert_generation_is_possible(this: &Value, args: &[Value]) -> Outcome {
    let instruction = &args[0];
    if !this
        .get("generationPolicy")?
        .call("isGenerationPossible", &[instruction])?
        .is_truthy()
    {
        return Err(php::exception(
            r"Sylius\Component\Promotion\Exception\FailedGenerationException",
            &[instruction],
        )?);
    }
    Ok(Value::Null)
}
