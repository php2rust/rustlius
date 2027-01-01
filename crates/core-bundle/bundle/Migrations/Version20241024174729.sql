-- description: Add a way to distinguish PaymentRequest gateway from Payum one.
-- platform: postgresql

-- up
ALTER TABLE sylius_gateway_config ADD use_payum BOOLEAN DEFAULT true NOT NULL;

-- down
ALTER TABLE sylius_gateway_config DROP use_payum;
