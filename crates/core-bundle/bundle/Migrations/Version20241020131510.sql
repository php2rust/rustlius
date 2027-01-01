-- description: Add position field to ProductImage entity and set positions for existing images.
-- platform: mysql

-- up
ALTER TABLE sylius_product_image ADD position INT NOT NULL;
SET @row_number = 0;
CREATE TEMPORARY TABLE IF NOT EXISTS image_count_per_product AS
                        SELECT sylius_product_image.owner_id, sylius_product_image.id AS image_id
                        FROM sylius_product_image
                        ORDER BY sylius_product_image.owner_id, sylius_product_image.id;
UPDATE sylius_product_image
                        JOIN (
                            SELECT owner_id, image_id, (@row_number := IF(@current_product = owner_id, @row_number + 1, 0)) AS position, @current_product := owner_id
                            FROM image_count_per_product
                        ) AS ranked_images ON ranked_images.image_id = sylius_product_image.id
                        SET sylius_product_image.position = ranked_images.position;
DROP TEMPORARY TABLE image_count_per_product;

-- down
ALTER TABLE sylius_product_image DROP position;
