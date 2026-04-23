SELECT owner_id,
       owner_display_name,
       owner_full_name,
       owner_profile_image_url_small,
       owner_profile_image_url_medium,
       owner_profile_image_url_large
FROM public.owners
LIMIT 1000;