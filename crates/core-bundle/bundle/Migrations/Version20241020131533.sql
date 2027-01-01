-- description: Add position field to ProductImage entity and set positions for existing images.
-- platform: postgresql

-- up
ALTER TABLE sylius_product_image ADD position INT DEFAULT 0;
CREATE TEMPORARY TABLE image_variants_count AS
                        SELECT sylius_product_image.id AS image_id, sylius_product_variant.product_id, COUNT(sylius_product_variant.id) AS variant_count
                        FROM sylius_product_image
                        JOIN sylius_product_image_product_variants AS piv ON sylius_product_image.id = piv.image_id
                        JOIN sylius_product_variant ON piv.variant_id = sylius_product_variant.id
                        GROUP BY sylius_product_image.id, sylius_product_variant.product_id;
WITH ranked_images AS (
                            SELECT sylius_product_image.id AS image_id,
                                   sylius_product_image.owner_id,
                                   ROW_NUMBER() OVER (PARTITION BY sylius_product_image.owner_id ORDER BY sylius_product_image.id) - 1 AS position_rank
                            FROM sylius_product_image
                        )
                        UPDATE sylius_product_image
                        SET position = ranked_images.position_rank
                        FROM ranked_images
                        WHERE sylius_product_image.id = ranked_images.image_id;
ALTER TABLE sylius_product_image ALTER COLUMN position SET NOT NULL;
ALTER TABLE sylius_product_image ALTER COLUMN position DROP DEFAULT;
DROP TABLE image_variants_count;

-- down
ALTER TABLE sylius_product_image DROP position;
