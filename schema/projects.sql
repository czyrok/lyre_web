CREATE    TABLE `projects` (
          `slug` VARCHAR(255) NOT NULL PRIMARY KEY,
          `next_slug` VARCHAR(255),
          `position` INTEGER NOT NULL,
          `pinned_position` INTEGER,
          `title` VARCHAR(255) NOT NULL,
          `image_url` VARCHAR(255) NOT NULL,
          `start_date` DATE NOT NULL,
          `end_date` DATE,
          `content` TEXT NOT NULL,
          `description` TEXT NOT NULL,
          `meta_keywords` TEXT NOT NULL,
          FOREIGN KEY (`next_slug`) REFERENCES `projects` (`slug`)
          );
