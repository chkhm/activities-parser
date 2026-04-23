SELECT version,
       description,
       installed_on,
       success,
       checksum,
       execution_time
FROM public._sqlx_migrations
LIMIT 1000;