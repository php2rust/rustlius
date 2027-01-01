-- What the example data of the shop does not have, for record_queries.php
UPDATE sylius_order SET state = 'cart', checkout_state = 'cart', checkout_completed_at = NULL, promotion_coupon_id = 1 WHERE id = 8;
UPDATE sylius_order SET promotion_coupon_id = 1 WHERE id = 1;
INSERT INTO sylius_exchange_rate (source_currency, target_currency, ratio, created_at)
  SELECT a.id, b.id, 0.85, '2026-01-02 03:04:05' FROM sylius_currency a, sylius_currency b WHERE a.code = 'USD' AND b.code = 'EUR';
INSERT INTO sylius_shipping_category (code, name, created_at) VALUES ('small', 'Small things', '2026-01-02 03:04:05'), ('large', 'Large things', '2026-01-02 03:04:05');
INSERT INTO sylius_shipping_method_rule (shipping_method_id, type, configuration) VALUES (1, 'total_weight_greater_than_or_equal', '{"weight": 5}');
INSERT INTO sylius_province (country_id, code, name, abbreviation) VALUES (1, 'US-NY', 'New York', 'NY'), (1, 'US-CA', 'California', NULL);
INSERT INTO sylius_taxon_image (owner_id, type, path) VALUES (1, 'main', 'aa/bb/cc.jpg');
INSERT INTO sylius_payment_request (hash, method_id, payment_id, state, action, payload, response_data, created_at)
  SELECT UNHEX('0190163b4a7a7c3e8c1f2b3d4e5f6071'), method_id, id, 'new', 'capture', 'N;', '[]', '2026-01-02 03:04:05' FROM sylius_payment WHERE order_id = 1;
INSERT INTO sylius_payment_request (hash, method_id, payment_id, state, action, payload, response_data, created_at)
  SELECT UNHEX('0190163b4a7a7c3e8c1f2b3d4e5f6072'), method_id, id, 'completed', 'capture', 'N;', '[]', '2026-01-02 03:04:06' FROM sylius_payment WHERE order_id = 1;
UPDATE sylius_product_review r, sylius_order_item i, sylius_product_variant v SET r.product_id = v.product_id, r.status = 'accepted' WHERE i.order_id = 1 AND v.id = i.variant_id AND r.id < 5;
