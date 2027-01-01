-- description: Add priority property to the Zone
-- platform: mysql

-- up
ALTER TABLE sylius_zone ADD priority INT NOT NULL DEFAULT 0;

-- down
ALTER TABLE sylius_zone DROP priority;
